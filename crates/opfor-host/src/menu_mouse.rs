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
//! 2. a menu is a set of sibling clips drawn from one template, or a page of rows whose timelines have a focus
//!    label, whatever their templates ([`groups`]); the focused item ([`focus_of`]) is read from the movie's own
//!    highlight: a focus frame label (`selected`, `checkedHilite`), the one item on another frame or with another
//!    look, or a selector bar drawn over one item;
//! 3. hovering an item steps the movie's focus to it with the pad's own D-pad events (`UIManager::SendAptInput`,
//!    `0x00F82020`), one step at a time, re-read after each, so lists that skip disabled items, wrap, scroll or are
//!    grids (the awards grid) land on the item under the pointer with the movie's own highlight and sound;
//! 4. a click on the focused item is the pad's A; on an option's arrows, Left / Right; on an option cycler, Right;
//!    on a slider, Left / Right until the knob is under the pointer (a drag keeps following it); the wheel is
//!    Up / Down; a right click is B. A click on an item not yet focused walks there first and waits for the
//!    highlight to come to rest; a click while no focus can be read (a highlight sliding) waits for one.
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
use crate::console_input::{APT_PAD_A, APT_PAD_DOWN, APT_PAD_LEFT, APT_PAD_RIGHT, APT_PAD_UP};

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

/// The items' boxes as the pointer sees them: an item's box is often its text field's layout box, wider than its
/// words, so in a row of items the box of one ends where the next one's begins (the words start at the box's left).
fn menu_boxes(s: &Snapshot, g: &Group) -> Vec<Option<Rect>> {
    let mut boxes: Vec<Option<Rect>> = g.items.iter().map(|&i| item_box(s, i)).collect();
    let all = boxes.clone();
    for (k, b) in boxes.iter_mut().enumerate() {
        let Some(r) = b.as_mut() else { continue };
        for (j, o) in all.iter().enumerate() {
            let Some(o) = o else { continue };
            let same_row = (r.y1.min(o.y1) - r.y0.max(o.y0)) > 0.5 * r.h().min(o.h());
            if j != k && same_row && o.x0 > r.x0 && o.x0 < r.x1 {
                r.x1 = o.x0;
            }
        }
    }
    boxes
}

fn overlap(a: &Rect, b: &Rect) -> f32 {
    let w = (a.x1.min(b.x1) - a.x0.max(b.x0)).max(0.0);
    let h = (a.y1.min(b.y1) - a.y0.max(b.y0)).max(0.0);
    w * h
}

/// No two items share more than half of the smaller one (stacked copies are pages or layers, not items).
fn apart(s: &Snapshot, items: &[usize]) -> bool {
    items.iter().enumerate().all(|(k, &a)| {
        items.iter().skip(k + 1).all(|&b| {
            let (ra, rb) = (item_box(s, a).unwrap(), item_box(s, b).unwrap());
            overlap(&ra, &rb) <= 0.5 * ra.area().min(rb.area())
        })
    })
}

/// The menus on screen:
/// - under one parent, two or more shown sprites from one character that sit apart (a list, a row of tabs, a
///   grid);
/// - under one parent, two or more shown sprites whose timelines have a focus state, whatever their templates
///   (a settings page: sliders, check boxes and option cyclers in one column, `character` 0). A menu of the
///   first kind inside one of these is dropped.
#[must_use]
pub fn groups(s: &Snapshot) -> Vec<Group> {
    let mut by_parent: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    let mut rows: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, n) in s.nodes.iter().enumerate() {
        let Some(p) = n.parent else { continue };
        if n.character == 0 || item_box(s, i).is_none() {
            continue;
        }
        by_parent.entry((p, n.character)).or_default().push(i);
        if n.focusable {
            rows.entry(p).or_default().push(i);
        }
    }
    let pages: Vec<Group> = rows
        .into_iter()
        .filter(|(_, items)| items.len() >= 2 && apart(s, items))
        .filter(|(_, items)| {
            let c0 = s.nodes[items[0]].character;
            items.iter().any(|&i| s.nodes[i].character != c0)
        })
        .map(|(parent, items)| Group {
            parent,
            character: 0,
            items,
        })
        .collect();
    let mut out: Vec<Group> = by_parent
        .into_iter()
        .filter(|(_, items)| items.len() >= 2 && apart(s, items))
        .filter(|(_, items)| {
            !pages
                .iter()
                .any(|pg| items.iter().all(|i| pg.items.contains(i)))
        })
        .map(|((parent, character), items)| Group {
            parent,
            character,
            items,
        })
        .collect();
    // an item of the list's template wrapped in a clip or two of its own (BFBC1's multiplayer UNLOCKS) is one of
    // the list's items
    for g in &mut out {
        let mut more = Vec::new();
        for c in s.children(g.parent) {
            if !s.nodes[c].shown || s.nodes[c].character == g.character {
                continue;
            }
            let mut at = c;
            for _ in 0..3 {
                let mut kids = s.children(at).filter(|&k| s.nodes[k].shown);
                let (Some(k), None) = (kids.next(), kids.next()) else {
                    break;
                };
                at = k;
                if s.nodes[at].character == g.character {
                    if item_box(s, at).is_some() {
                        more.push(at);
                    }
                    break;
                }
            }
        }
        if !more.is_empty() {
            let mut all = g.items.clone();
            all.extend(more);
            if apart(s, &all) {
                g.items = all;
            }
        }
    }
    // a grid built as columns (or rows) of one template each: the cells of one character under sibling parents
    // are one menu, so the focus can be walked across them
    let mut merged: Vec<Group> = Vec::new();
    for g in out {
        let gp = s.nodes[g.parent].parent;
        let pc = s.nodes[g.parent].character;
        if let Some(m) = merged.iter_mut().find(|m| {
            m.character == g.character
                && m.character != 0
                && s.nodes[m.parent].parent == gp
                && gp.is_some()
                && s.nodes[m.parent].character == pc
        }) {
            let mut all = m.items.clone();
            all.extend(&g.items);
            if apart(s, &all) {
                m.items = all;
                continue;
            }
        }
        merged.push(g);
    }
    // parts of a settings page's rows (their name and value fields) are not menus of their own
    let mut out: Vec<Group> = merged
        .into_iter()
        .filter(|g| {
            !pages.iter().any(|pg| {
                g.items
                    .iter()
                    .all(|&i| pg.items.iter().any(|&r| r != i && s.within(i, r)))
            })
        })
        .collect();
    out.extend(pages);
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
    let first_other = |k: usize| {
        vals.iter()
            .enumerate()
            .find(|(j, _)| *j != k)
            .map(|(_, v)| *v)
    };
    (0..vals.len()).find(|&k| {
        let Some(common) = first_other(k) else {
            return false;
        };
        vals[k] != common && vals.iter().enumerate().all(|(j, v)| j == k || *v == common)
    })
}

pub use crate::apt_tree::is_focus_label;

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
    let mut keys: Vec<&String> = maps[0]
        .keys()
        .filter(|k| maps.iter().all(|m| m.contains_key(*k)))
        .collect();
    if keys.is_empty() {
        return None;
    }
    keys.sort();
    Some(
        maps.iter()
            .map(|m| {
                keys.iter().fold(0xCBF2_9CE4_8422_2325u64, |h, k| {
                    let (shown, frame) = m[*k];
                    (h ^ (u64::from(shown) | u64::from(frame) << 1))
                        .wrapping_mul(0x0100_0000_01B3)
                        .rotate_left(5)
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
    if labels.iter().filter(|l| **l).count() == 1
        && g.items.iter().all(|&i| s.nodes[i].label.is_some())
    {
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
    if let Some(k) = highlight_over(s, g) {
        return Some(k);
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
    let boxes: Vec<Rect> = menu_boxes(s, g).into_iter().collect::<Option<_>>()?;
    let scope = s.nodes[g.parent].parent.unwrap_or(g.parent);
    let mut found: Option<usize> = None;
    for d in s.descendants(scope) {
        // the items, their parts, and the clips an item is wrapped in
        if g.items.contains(&d) || g.items.iter().any(|&i| s.within(d, i) || s.within(i, d)) {
            continue;
        }
        let n = &s.nodes[d];
        if !n.shown || n.kind != KIND_SPRITE {
            continue;
        }
        let Some(b) = n.bounds else { continue };
        // an item's box is often its text field's layout box, wider than the words: the clip counts by how much
        // of the smaller of the two they share, and its centre must sit in the item it marks
        let covers: Vec<f32> = boxes
            .iter()
            .map(|r| overlap(&b, r) / r.area().min(b.area()).max(1.0))
            .collect();
        if covers.iter().filter(|c| **c >= 0.6).count() > 1 {
            continue; // a backdrop behind several items
        }
        let (cx, cy) = (b.cx(), b.cy());
        let mut order: Vec<usize> = (0..boxes.len()).collect();
        order.sort_by(|&i, &j| covers[j].total_cmp(&covers[i]));
        let k = order[0];
        let second = order.get(1).map_or(0.0, |&j| covers[j]);
        if covers[k] < 0.5 || !(boxes[k].contains(cx, cy) || second < covers[k] * 0.5) {
            continue;
        }
        if b.area() <= boxes[k].area() * 2.5 {
            if found.is_some_and(|f| f != k) {
                return None;
            }
            found = Some(k);
        }
    }
    found
}

/// Where a walk in each menu starts (the focused item's node): its own focus, else the focus of a menu next to
/// it (the one menu with a focus among those under the same grandparent: a grid's cells and the row of slots
/// below it, the D-pad crosses between them). A menu with neither is decoration.
#[must_use]
pub fn walk_from(s: &Snapshot, gs: &[Group], foci: &[Option<usize>]) -> Vec<Option<usize>> {
    let gp = |g: &Group| s.nodes[g.parent].parent;
    gs.iter()
        .enumerate()
        .map(|(gi, g)| {
            if let Some(f) = foci[gi] {
                return Some(g.items[f]);
            }
            // the most precise focus (the smallest box) when several menus there have one
            gs.iter()
                .enumerate()
                .filter(|(j, o)| {
                    *j != gi
                        && gp(o).is_some()
                        && gp(o) == gp(g)
                        && o.character != 0
                        && g.character != 0
                })
                // never a menu inside another's items, or around them
                .filter(|(_, o)| {
                    !g.items
                        .iter()
                        .any(|&i| o.items.iter().any(|&r| s.within(i, r) || s.within(r, i)))
                })
                .filter_map(|(j, o)| foci[j].map(|f| o.items[f]))
                .filter_map(|l| item_box(s, l).map(|b| (l, b.area())))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(l, _)| l)
        })
        .collect()
}

/// The item under the pointer: the smallest item box of any menu a walk can start in that holds it (a set of
/// clips with no focus is decoration). `(group, position)`.
#[must_use]
pub fn hit(
    s: &Snapshot,
    gs: &[Group],
    from: &[Option<usize>],
    x: f32,
    y: f32,
) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize, f32)> = None;
    for (gi, g) in gs.iter().enumerate() {
        if from.get(gi).copied().flatten().is_none() {
            continue;
        }
        for (k, b) in menu_boxes(s, g).into_iter().enumerate() {
            let Some(b) = b else { continue };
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
            if name_has(
                &n.name,
                &["leftarr", "arrowl", "arrow_l", "arrl", "left_arrow", "prev"],
            ) {
                return Some(Part::Arrow(APT_PAD_LEFT));
            }
            if name_has(
                &n.name,
                &[
                    "rightarr",
                    "arrowr",
                    "arrow_r",
                    "arrr",
                    "right_arrow",
                    "next",
                ],
            ) {
                return Some(Part::Arrow(APT_PAD_RIGHT));
            }
        }
        if slider.is_none() && name_has(&n.name, &["slider", "sliderbar", "track"]) {
            slider = Some((d, b));
        }
    }
    let (sd, track) = slider?;
    if !(track.contains(x, y)
        || (y >= track.y0 - 12.0
            && y <= track.y1 + 12.0
            && x >= track.x0 - 12.0
            && x <= track.x1 + 12.0))
    {
        return None;
    }
    let knob = s
        .descendants(sd)
        .into_iter()
        .filter(|&d| s.nodes[d].shown)
        .filter_map(|d| {
            let n = &s.nodes[d];
            let b = n.bounds?;
            name_has(
                &n.name,
                &[
                    "knob", "handle", "thumb", "marker", "pointer", "nub", "grip",
                ],
            )
            .then_some(b)
        })
        .next()
        .or_else(|| segment_knob(s, sd, &track));
    Some(Part::Slider { track, knob })
}

/// A slider drawn as a row of segments of one template (BFBC1: the filled ones on a later frame; BF1943: one mark
/// on its own frame, the empty ones drawing nothing): the last segment on a later frame stands for the knob, a
/// sliver at the track's start when there is none.
fn segment_knob(s: &Snapshot, slider: usize, track: &Rect) -> Option<Rect> {
    let mut by_char: HashMap<usize, Vec<(Option<Rect>, u32)>> = HashMap::new();
    for d in s.descendants(slider) {
        let n = &s.nodes[d];
        if let (true, KIND_SPRITE, Some(f)) = (n.shown, n.kind, n.frame) {
            by_char.entry(n.character).or_default().push((n.bounds, f));
        }
    }
    // the segments come in display order, left to right
    let segs = by_char
        .into_values()
        .filter(|v| v.len() >= 3)
        .max_by_key(Vec::len)?;
    match segs.iter().rposition(|(_, f)| *f > 0) {
        Some(k) => segs[k].0,
        None => Some(Rect {
            x0: track.x0 - 4.0,
            y0: track.y0,
            x1: track.x0,
            y1: track.y1,
        }),
    }
}

/// An option cycler: a row whose value changes with Left / Right (named so, or with arrow parts) and no slider.
fn is_cycler(s: &Snapshot, item: usize) -> bool {
    let own = name_has(
        &s.nodes[item].name,
        &["toggle", "cycle", "spin", "choice", "option", "picker"],
    );
    let parts = s.descendants(item).into_iter().map(|d| &s.nodes[d].name);
    let (mut value, mut slider) = (false, false);
    for n in parts {
        // arrows, or a value field beside the row's name (`txtHolder`, `choice`)
        value |= name_has(
            n,
            &[
                "leftarr",
                "rightarr",
                "arrowl",
                "arrowr",
                "arrow_l",
                "arrow_r",
                "txtholder",
                "choice",
            ],
        );
        slider |= name_has(n, &["slider", "track"]);
    }
    !slider && (own || value)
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
    /// The focus read last frame, and for how many frames running it has read the same: a highlight that slides
    /// to the next item reads the old one for a while, so a step waits for the reading to settle.
    last_seen: Option<usize>,
    stable: u32,
    stalls: u32,
    /// Activate (A) once the focus is there (a click on an item not yet focused).
    then_activate: bool,
}

/// Frames to let the movie take a step before reading again, and the most to wait.
const SETTLE_FRAMES: u32 = 2;
const STEP_TIMEOUT: u32 = 30;
/// Frames a click on a screen with menus but no focus to read waits for one (a highlight sliding between items, a
/// page coming in) before it is taken as the screen's A (a dialog with one button).
const NO_FOCUS_FRAMES: u32 = 20;

/// Frames the focus must read the same before the next step.
const STABLE_FRAMES: u32 = 4;
const MAX_STALLS: u32 = 2;

/// The pointer's state across frames.
#[derive(Debug, Default)]
pub struct Planner {
    pub looks: Looks,
    walk: Option<Walk>,
    /// An item the focus could not reach (until the pointer leaves it).
    unreachable: Option<usize>,
    /// A slider being set (a click: to the clicked point; a drag: following the pointer).
    slide: Option<Slide>,
    last_hover: Option<usize>,
    /// A click not yet placed (no focus could be read when it came): retried for a few frames.
    pending_click: Option<u32>,
}

#[derive(Debug, Clone, Copy)]
struct Slide {
    /// The focused item's address.
    item: usize,
    /// The stage x the knob is taken to.
    x: f32,
    held: bool,
    wait: u32,
    steps: u32,
    knob_at: Option<f32>,
    /// The knob read last frame: a slider's segments animate after a step, so it is read again until it stays.
    knob_seen: Option<f32>,
    stalls: u32,
}

/// The most steps one slider click takes (a full track of the menus' sliders is 10 to 20).
const MAX_SLIDE_STEPS: u32 = 40;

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
        // a click that came while no focus could be read is placed once one can, or taken as the screen's A
        let mut p = p;
        let mut retry = None;
        if p.pressed {
            self.pending_click = None;
        } else if let Some(n) = self.pending_click.take() {
            p.pressed = true;
            p.released = true;
            p.held = false;
            retry = Some(n);
        }
        let from = walk_from(s, &gs, &foci);
        let hovered = hit(s, &gs, &from, p.x, p.y);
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

        // a slider being set: a drag follows the pointer while the button is held; a click goes on to the clicked
        // point after the release, until the knob is there or stops moving
        if let Some(mut sl) = self.slide.take() {
            if p.held && !p.released {
                sl.x = p.x;
            } else {
                sl.held = false;
            }
            let Some(i) = s.nodes.iter().position(|n| n.addr == sl.item) else {
                return (out, seen);
            };
            sl.wait = sl.wait.saturating_sub(1);
            if sl.wait > 0 {
                self.slide = Some(sl);
                return (out, seen);
            }
            let Some(Part::Slider { track, knob }) = slider_of(s, i) else {
                return (out, seen);
            };
            let at = knob.map(|k| k.cx());
            if at != sl.knob_seen {
                sl.knob_seen = at;
                sl.wait = SETTLE_FRAMES;
                self.slide = Some(sl);
                return (out, seen);
            }
            if sl.steps > 0 && at.is_some() && at == sl.knob_at {
                sl.stalls += 1;
            }
            match slider_step(&track, knob.as_ref(), sl.x) {
                Some(code) if sl.stalls <= MAX_STALLS && sl.steps < MAX_SLIDE_STEPS => {
                    out.push(Out::Tap(code));
                    sl.steps += 1;
                    sl.wait = SETTLE_FRAMES;
                    sl.knob_at = at;
                    self.slide = Some(sl);
                }
                _ if sl.held => {
                    sl.wait = SETTLE_FRAMES;
                    sl.stalls = 0;
                    sl.steps = 0;
                    sl.knob_at = at;
                    self.slide = Some(sl);
                }
                _ => {}
            }
            return (out, seen);
        }

        // the walk toward the hovered (or clicked) item
        if let Some((g, k)) = hovered {
            self.pending_click = None;
            let target = s.nodes[gs[g].items[k]].addr;
            let then_activate = p.pressed;
            match foci[g] {
                Some(f) if f == k => {
                    seen.focused = seen.hovered.clone();
                    let was_walking = self.walk.take();
                    // a walk that lands reads the focus there for a few frames first (a sliding highlight passes
                    // over items on its way)
                    if let Some(mut w) =
                        was_walking.filter(|w| w.target == target && w.steps > 0 && !p.pressed)
                    {
                        let here = gs[g].items[k];
                        if w.last_seen == Some(here) {
                            w.stable += 1;
                        } else {
                            w.last_seen = Some(here);
                            w.stable = 0;
                        }
                        if w.stable < STABLE_FRAMES {
                            w.wait += 1;
                            self.walk = Some(w);
                            return (out, seen);
                        }
                        if !w.then_activate {
                            return (out, seen);
                        }
                    } else if !p.pressed {
                        return (out, seen);
                    }
                    {
                        let item = gs[g].items[k];
                        match part_at(s, item, p.x, p.y) {
                            Some(Part::Arrow(code)) => out.push(Out::Tap(code)),
                            Some(Part::Slider { track, knob }) => {
                                let at = knob.map(|k| k.cx());
                                if let Some(code) = slider_step(&track, knob.as_ref(), p.x) {
                                    out.push(Out::Tap(code));
                                }
                                self.slide = Some(Slide {
                                    item: target,
                                    x: p.x,
                                    held: p.held && !p.released,
                                    wait: SETTLE_FRAMES,
                                    steps: 1,
                                    knob_at: at,
                                    knob_seen: at,
                                    stalls: 0,
                                });
                            }
                            // the value of an option cycler moves on (Right); a right click (B) leaves the page
                            _ if is_cycler(s, item) => out.push(Out::Tap(APT_PAD_RIGHT)),
                            _ => out.push(Out::Tap(APT_PAD_A)),
                        }
                    }
                }
                _ if self.unreachable != Some(target) && from[g].is_some() => {
                    let fi = from[g].unwrap_or_default();
                    let (Some(fb), Some(tb)) = (item_box(s, fi), item_box(s, gs[g].items[k]))
                    else {
                        return (out, seen);
                    };
                    // the focus follows the pointer only when the pointer moves (or clicks): keys and the pad move
                    // it away from a pointer that stays still
                    if !p.moved
                        && !p.pressed
                        && self.walk.as_ref().is_none_or(|w| w.target != target)
                    {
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
                            last_seen: None,
                            stable: 0,
                            stalls: 0,
                            then_activate,
                        },
                    };
                    let mut w = walk;
                    w.wait += 1;
                    let moved_since = w.focus_at_step != Some(fi);
                    if w.last_seen == Some(fi) {
                        w.stable += 1;
                    } else {
                        w.last_seen = Some(fi);
                        w.stable = 0;
                    }
                    if w.wait >= STEP_TIMEOUT
                        || (moved_since && w.wait >= SETTLE_FRAMES && w.stable >= STABLE_FRAMES)
                    {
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
                        w.focus_at_step = Some(fi);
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
            if gs.is_empty() || retry == Some(0) {
                // no menu on screen (the Start screen), or none took a focus while the click waited (a dialog
                // with one button)
                out.push(Out::Tap(APT_PAD_A));
            } else {
                // a highlight on its way between items, a page coming in: try again next frame
                self.pending_click = Some(retry.map_or(NO_FOCUS_FRAMES, |n| n - 1));
            }
        } else if p.pressed {
            self.pending_click = None;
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
        live.planner.slide = None;
        return;
    }
    let probe = PROBE.load(Ordering::Relaxed);
    let Some(snap) =
        crate::apt_tree::snapshot(&crate::apt_tree::GameMem, if probe { 40 } else { 0 })
    else {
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
        let _ = crate::console_input::send_edge(
            mode,
            crate::console_input::AptPadEvent::new(code, true),
        );
        let _ = crate::console_input::send_edge(
            mode,
            crate::console_input::AptPadEvent::new(code, false),
        );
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
                format!(
                    " -> {:?}",
                    outs.iter()
                        .map(|Out::Tap(c)| format!("{c:#X}"))
                        .collect::<Vec<_>>()
                )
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
    let _ = writeln!(
        t,
        "=== menu06 tree: {} nodes, {} menus",
        s.nodes.len(),
        gs.len()
    );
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
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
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
        let from = [Some(gs[0].items[2])];
        assert_eq!(hit(&s, &gs, &from, x, y), Some((0, 4)));
        assert_eq!(hit(&s, &gs, &from, 10.0, 10.0), None);
        assert_eq!(
            hit(&s, &gs, &[None], x, y),
            None,
            "a set with no focus is decoration"
        );
    }

    #[test]
    fn frame_labels_and_frames_mark_the_focus() {
        assert!(is_focus_label("selected") && is_focus_label("Over") && is_focus_label("on"));
        assert!(
            !is_focus_label("unselected") && !is_focus_label("off") && !is_focus_label("inactive")
        );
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
        assert_eq!(
            focus_of(&s, &g, &mut Looks::default()),
            Some(1),
            "the odd frame"
        );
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
        assert_eq!(
            focus_of(&s, &two, &mut Looks::default()),
            None,
            "nothing learned: no guess"
        );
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
            vec![
                Out::Tap(APT_PAD_UP),
                Out::Tap(APT_PAD_UP),
                Out::Tap(APT_PAD_A)
            ]
        );
    }

    #[test]
    fn a_still_pointer_does_not_pull_the_focus_back_from_the_keys() {
        let (m, root, _) = list(4, 0);
        let mut pl = Planner::default();
        let (x, y) = at(2);
        let s = snapshot_from(&m, root, 0).unwrap();
        let (outs, seen) = pl.frame(
            &s,
            Pointer {
                x,
                y,
                ..Pointer::default()
            },
        );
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
    fn an_item_wrapped_in_a_clip_of_its_own_is_one_of_the_list() {
        let (mut m, root, _) = list(3, 0);
        let wrap = m.sprite();
        let bg = m.shape(300.0, 40.0);
        let s0 = snapshot_from(&m, root, 0).unwrap();
        let page = s0.nodes.iter().position(|n| n.name == "page").unwrap();
        let b0 = s0.nodes.iter().position(|n| n.name == "b0").unwrap();
        let (page_addr, row0) = (s0.nodes[page].addr, s0.nodes[b0].character);
        let w = m.item("wrap", wrap, Some(page_addr), 0.0, 150.0, true);
        let inner = m.item("b3", row0, Some(w), 0.0, 0.0, true);
        m.item("bg", bg, Some(inner), 0.0, 0.0, true);
        let s = snapshot_from(&m, root, 0).unwrap();
        let gs = groups(&s);
        assert_eq!(gs.len(), 1);
        assert_eq!(gs[0].items.len(), 4);
        assert!(gs[0].items.iter().any(|&i| s.nodes[i].name == "b3"));
    }

    #[test]
    fn no_menu_on_screen_a_click_is_the_pad_s_a() {
        let mut m = FakeMem::new();
        let movie = m.character(KIND_MOVIE, None);
        let root = m.item("root", movie, None, 0.0, 0.0, true);
        let s = snapshot_from(&m, root, 0).unwrap();
        let mut pl = Planner::default();
        let click = Pointer {
            x: 640.0,
            y: 360.0,
            pressed: true,
            held: true,
            ..Pointer::default()
        };
        let still = |x: f32, y: f32| Pointer {
            x,
            y,
            ..Pointer::default()
        };
        // no menu on screen (the Start screen): at once
        let (outs, _) = pl.frame(&s, click);
        assert_eq!(outs, vec![Out::Tap(APT_PAD_A)]);
        // a menu whose focus cannot be read: the click waits for one, then is the screen's A, once
        let (m0, root0, _) = list(3, 99);
        let s0 = snapshot_from(&m0, root0, 0).unwrap();
        let (x, y) = at(1);
        let mut all = Vec::new();
        for f in 0..40 {
            let (outs, _) = pl.frame(
                &s0,
                if f == 0 {
                    Pointer { x, y, ..click }
                } else {
                    still(x, y)
                },
            );
            all.extend(outs);
        }
        assert_eq!(all, vec![Out::Tap(APT_PAD_A)]);
        // a highlight that comes to rest under the waiting click: the click is that item's
        let (m1, root1, _) = list(3, 1);
        let s1 = snapshot_from(&m1, root1, 0).unwrap();
        let mut pl = Planner::default();
        let mut all = Vec::new();
        for f in 0..10 {
            let snap = if f < 5 { &s0 } else { &s1 };
            let (outs, _) = pl.frame(
                snap,
                if f == 0 {
                    Pointer { x, y, ..click }
                } else {
                    still(x, y)
                },
            );
            all.extend(outs);
        }
        assert_eq!(all, vec![Out::Tap(APT_PAD_A)]);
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
            let it = m.item(
                &format!("s{k}"),
                row,
                Some(root),
                100.0,
                100.0 + 50.0 * k as f32,
                true,
            );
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
        assert_eq!(
            part_at(&s, i0, 410.0, 120.0),
            Some(Part::Arrow(APT_PAD_LEFT))
        );
        assert_eq!(
            part_at(&s, i0, 670.0, 120.0),
            Some(Part::Arrow(APT_PAD_RIGHT))
        );
        assert_eq!(part_at(&s, i0, 200.0, 120.0), None);
        let Some(Part::Slider { track, knob }) = part_at(&s, i1, 550.0, 170.0) else {
            panic!("no slider");
        };
        assert_eq!(
            slider_step(&track, knob.as_ref(), 550.0),
            Some(APT_PAD_RIGHT)
        );
        assert_eq!(
            slider_step(&track, knob.as_ref(), 305.0),
            Some(APT_PAD_LEFT)
        );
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

/// Live trees from MENU-06's probe (`fixtures/*.tsv`, one display item per line: index, parent, depth, kind, visible,
/// character, frame, label, name, world box), replayed through the planner. Not committed (the names come from the
/// game's movies): set `MENU06_FIXTURES` to a folder of them to run.
#[cfg(test)]
mod live_fixtures {
    use super::*;
    use crate::apt_tree::{Node, Rect, Snapshot, finish};

    pub fn load(path: &std::path::Path) -> Snapshot {
        parse(&std::fs::read_to_string(path).unwrap())
    }

    pub fn parse(text: &str) -> Snapshot {
        let mut nodes: Vec<Node> = Vec::new();
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            let parent: i64 = c[1].parse().unwrap();
            let parent = usize::try_from(parent).ok();
            let visible = c[4] == "1";
            let shown = visible && parent.is_none_or(|p| nodes[p].shown);
            let kind: u32 = c[3].parse().unwrap();
            let f = |k: usize| c[k].parse::<f32>().ok();
            let bounds = match (f(9), f(10), f(11), f(12)) {
                (Some(x0), Some(y0), Some(x1), Some(y1)) if shown => Some(Rect { x0, y0, x1, y1 }),
                _ => None,
            };
            let frame: i64 = c[6].parse().unwrap();
            nodes.push(Node {
                addr: nodes.len() + 1,
                parent,
                depth: c[2].parse().unwrap(),
                name: if c[8] == "-" {
                    String::new()
                } else {
                    c[8].to_string()
                },
                character: c[5].parse().unwrap(),
                kind,
                visible,
                shown,
                bounds,
                look: 0,
                frame: u32::try_from(frame).ok(),
                label: (c[7] != "-").then(|| c[7].to_string()),
                focusable: c.get(13).is_some_and(|l| l.split('|').any(is_focus_label)),
                probe: Vec::new(),
            });
        }
        let mut s = Snapshot { nodes };
        finish(&mut s);
        s
    }

    /// BFBC1's main menu: a row of tabs whose boxes are their text fields' (200 wide), each overlapping the next;
    /// a selector bar over the third. The pointer over a tab's words hits that tab, and the bar marks its focus.
    #[test]
    fn a_row_of_wide_text_fields_hits_the_tab_under_the_pointer() {
        let mut t = String::from(
            "0	-1	0	9	1	1	-1	-	root	-	-	-	-	
",
        );
        let mut n = 1;
        for (k, x) in [109.6f32, 283.6, 449.6, 564.6].iter().enumerate() {
            t += &format!(
                "{n}	0	1	5	1	50	0	-	tab{k}	-	-	-	-	
"
            );
            t += &format!(
                "{}	{n}	2	2	1	60	-1	-	field	{x}	600.5	{}	621.7	
",
                n + 1,
                x + 200.0
            );
            n += 2;
        }
        t += &format!(
            "{n}	0	1	5	1	70	0	-	bar	-	-	-	-	
"
        );
        t += &format!(
            "{}	{n}	2	1	1	80	-1	-	-	438	593	546	621	
",
            n + 1
        );
        let s = parse(&t);
        let gs = groups(&s);
        assert_eq!(gs.len(), 1);
        let f = focus_of(&s, &gs[0], &mut Looks::default());
        assert_eq!(f, Some(2), "the bar marks the third tab");
        let from = walk_from(&s, &gs, &[f]);
        assert_eq!(
            hit(&s, &gs, &from, 600.0, 610.0),
            Some((0, 3)),
            "EXTRAS, not the field of OPTIONS under it"
        );
        assert_eq!(hit(&s, &gs, &from, 400.0, 610.0), Some((0, 1)));
    }

    #[test]
    fn replay_live_fixtures() {
        let Ok(dir) = std::env::var("MENU06_FIXTURES") else {
            return;
        };
        let mut paths: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        paths.sort();
        for p in paths
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "tsv"))
        {
            let s = load(p);
            let mut looks = Looks::default();
            println!("== {}: {} nodes", p.display(), s.nodes.len());
            for g in groups(&s) {
                let f = focus_of(&s, &g, &mut looks);
                let bx = menu_boxes(&s, &g);
                let names: Vec<String> = g
                    .items
                    .iter()
                    .zip(&bx)
                    .map(|(&i, b)| {
                        format!(
                            "{} {:?}",
                            s.path(i),
                            b.map(|r| [r.x0 as i32, r.y0 as i32, r.x1 as i32, r.y1 as i32])
                        )
                    })
                    .collect();
                println!(
                    "  menu {} items={} focus={:?}\n    {}",
                    s.path(g.parent),
                    g.items.len(),
                    f,
                    names.join("\n    ")
                );
            }
        }
    }
}
