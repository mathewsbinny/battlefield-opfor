//! OPFOR's Frame-0 ActionScript 2 mouse hover / click hit-test for console-ported APT movies.
//!
//! The program (a `Mouse.addListener` object with `onMouseMove` and `onMouseDown`) is assembled by
//! [`crate::avm`], so its operand alignment, function body sizes and branch offsets are computed, and
//! every injection is checked against the suite's rules before it is written (spec APT-CODE-5: a
//! function body ends on its stated size, never on an End).
//!
//! An earlier hand-assembled version (battlefield-opfor 34dd233) ended both function bodies with an
//! End (0x00), which the suite's `aptcheck check` reports as `end-in-function`. [`inject`] recognises
//! any earlier injection (its `ConstantPool` names `_root`, `__opforMouseInit`) and rewrites it in place.

use crate::avm::{
    self, Ins, OP_BRANCH_ALWAYS as BRA, OP_BRANCH_IF_FALSE as BRF, OP_BRANCH_IF_TRUE as BRT, OP_END,
};
use crate::bigf::{self, BigfEntry};

/// The constant-pool strings, in pool order (the program's `Ins::Pool` indices).
pub const STRINGS: [&str; 24] = [
    "_root",
    "__opforMouseInit",
    "__opforHoverClip",
    "Mouse",
    "addListener",
    "onMouseMove",
    "onMouseDown",
    "_xmouse",
    "_ymouse",
    "_visible",
    "hitTest",
    "items",
    "length",
    "selectItem",
    "onRollOver",
    "onPress",
    "onRelease",
    "__ml",
    "__k",
    "__c",
    "__arr",
    "__i",
    "__it",
    "__h",
];

const ROOT: u8 = 0;
const INIT: u8 = 1;
const HOVER: u8 = 2;
const MOUSE: u8 = 3;
const ADD_LISTENER: u8 = 4;
const ON_MOUSE_MOVE: u8 = 5;
const ON_MOUSE_DOWN: u8 = 6;
const XMOUSE: u8 = 7;
const YMOUSE: u8 = 8;
const VISIBLE: u8 = 9;
const HIT_TEST: u8 = 10;
const ITEMS: u8 = 11;
const LENGTH: u8 = 12;
const SELECT_ITEM: u8 = 13;
const ON_ROLL_OVER: u8 = 14;
const ON_PRESS: u8 = 15;
const ON_RELEASE: u8 = 16;
const ML: u8 = 17;
const K: u8 = 18;
const C: u8 = 19;
const ARR: u8 = 20;
const I: u8 = 21;
const IT: u8 = 22;
const H: u8 = 23;

// opcodes (spec APT-CODE-1, apt.NAMES)
const POP: u8 = 0x17;
const GET_VARIABLE: u8 = 0x1C;
const INIT_OBJECT: u8 = 0x43;
const LESS2: u8 = 0x48;
const EQUALS2: u8 = 0x49;
const PUSH_DUPLICATE: u8 = 0x4C;
const GET_MEMBER: u8 = 0x4E;
const SET_MEMBER: u8 = 0x4F;
const INCREMENT: u8 = 0x50;
const ENUMERATE2: u8 = 0x55;
const PUSH_ZERO: u8 = 0x59;
const PUSH_ONE: u8 = 0x5A;
const PUSH_NULL: u8 = 0x5B;
const PUSH_UNDEFINED: u8 = 0x5C;
const PUSH_TRUE: u8 = 0x73;
const PUSH_CONSTANT: u8 = 0xA2;
const SET_STRING_VAR: u8 = 0xA6;
const GET_NAMED_MEMBER: u8 = 0xAF;
const CALL_NAMED_METHOD_POP: u8 = 0xB2;
const CALL_NAMED_METHOD: u8 = 0xB3;

fn op(o: u8) -> Ins {
    Ins::Op(o)
}
fn push(ix: u8) -> Ins {
    Ins::Pool(PUSH_CONSTANT, ix)
}
fn member(ix: u8) -> Ins {
    Ins::Pool(GET_NAMED_MEMBER, ix)
}
fn set_var(name: &str) -> Ins {
    Ins::Str(SET_STRING_VAR, name.to_string())
}

/// `push <name>; GetVariable`
fn var(ix: u8) -> [Ins; 2] {
    [push(ix), op(GET_VARIABLE)]
}

/// `<obj>.hitTest(_root._xmouse, _root._ymouse, true)`, leaving its result on the stack.
fn hit_test(obj: u8) -> Vec<Ins> {
    let mut v = vec![op(PUSH_TRUE)];
    v.extend(var(ROOT));
    v.push(member(YMOUSE));
    v.extend(var(ROOT));
    v.push(member(XMOUSE));
    v.push(Ins::PushByte(3));
    v.extend(var(obj));
    v.push(Ins::Pool(CALL_NAMED_METHOD, HIT_TEST));
    v
}

/// `_root.__opforHoverClip = <obj>`
fn set_hover(obj: u8) -> Vec<Ins> {
    let mut v = Vec::new();
    v.extend(var(ROOT));
    v.push(push(HOVER));
    v.extend(var(obj));
    v.push(op(SET_MEMBER));
    v
}

/// `<obj>.<name> == undefined`
fn is_undefined(obj: u8, name: u8) -> Vec<Ins> {
    let mut v = Vec::new();
    v.extend(var(obj));
    v.push(member(name));
    v.extend([op(PUSH_UNDEFINED), op(EQUALS2)]);
    v
}

/// `onMouseMove`: for each `__k` in `_root`: a list `__c` with `items` and `selectItem` selects the
/// first visible item under the mouse; else a visible `__c` with `onRollOver` under the mouse is
/// rolled over. The hovered clip goes to `_root.__opforHoverClip`; the enumeration is drained.
fn on_mouse_move() -> Vec<Ins> {
    const NEXT: usize = 1;
    const DONE: usize = 2;
    const BUTTON: usize = 3;
    const LOOP: usize = 4;
    const INC: usize = 5;
    const DRAIN: usize = 6;
    let mut b = Vec::new();
    b.extend(var(ROOT));
    b.push(op(ENUMERATE2));
    // NEXT: the next key, or the null that ends the enumeration
    b.extend([
        Ins::Label(NEXT),
        op(PUSH_DUPLICATE),
        op(PUSH_NULL),
        op(EQUALS2),
        Ins::Branch(BRT, DONE),
    ]);
    b.push(set_var("__k"));
    b.extend(var(ROOT));
    b.extend(var(K));
    b.extend([op(GET_MEMBER), set_var("__c")]);
    b.extend(var(C));
    b.extend([member(ITEMS), set_var("__arr")]);
    b.extend(var(ARR));
    b.extend([op(PUSH_UNDEFINED), op(EQUALS2), Ins::Branch(BRT, BUTTON)]);
    b.extend(is_undefined(C, SELECT_ITEM));
    b.push(Ins::Branch(BRT, BUTTON));
    b.extend([op(PUSH_ZERO), set_var("__i")]);
    // LOOP: while __i < __arr.length
    b.push(Ins::Label(LOOP));
    b.extend(var(I));
    b.extend(var(ARR));
    b.extend([member(LENGTH), op(LESS2), Ins::Branch(BRF, NEXT)]);
    b.extend(var(ARR));
    b.extend(var(I));
    b.extend([op(GET_MEMBER), set_var("__it")]);
    b.extend(var(IT));
    b.extend([member(VISIBLE), Ins::Branch(BRF, INC)]);
    b.extend(hit_test(IT));
    b.push(Ins::Branch(BRF, INC));
    b.extend(var(I));
    b.push(op(PUSH_ONE));
    b.extend(var(C));
    b.push(Ins::Pool(CALL_NAMED_METHOD_POP, SELECT_ITEM));
    b.extend(set_hover(IT));
    b.push(Ins::Branch(BRA, DRAIN));
    // INC: __i++
    b.push(Ins::Label(INC));
    b.extend(var(I));
    b.extend([op(INCREMENT), set_var("__i"), Ins::Branch(BRA, LOOP)]);
    // BUTTON: a visible clip with onRollOver under the mouse
    b.push(Ins::Label(BUTTON));
    b.extend(var(C));
    b.extend([member(VISIBLE), Ins::Branch(BRF, NEXT)]);
    b.extend(is_undefined(C, ON_ROLL_OVER));
    b.push(Ins::Branch(BRT, NEXT));
    b.extend(hit_test(C));
    b.push(Ins::Branch(BRF, NEXT));
    b.push(op(PUSH_ZERO));
    b.extend(var(C));
    b.push(Ins::Pool(CALL_NAMED_METHOD_POP, ON_ROLL_OVER));
    b.extend(set_hover(C));
    // DRAIN: pop the keys left on the stack down to the null
    b.extend([
        Ins::Label(DRAIN),
        op(PUSH_DUPLICATE),
        op(PUSH_NULL),
        op(EQUALS2),
        Ins::Branch(BRT, DONE),
    ]);
    b.extend([op(POP), Ins::Branch(BRA, DRAIN)]);
    // DONE: pop the null; the body ends on its size (no End, APT-CODE-5)
    b.extend([Ins::Label(DONE), op(POP)]);
    b
}

/// `onMouseDown`: the hovered clip, when visible and under the mouse, gets `onPress()` or else
/// `onRelease()`.
fn on_mouse_down() -> Vec<Ins> {
    const END: usize = 11;
    const RELEASE: usize = 12;
    let mut b = Vec::new();
    b.extend(var(ROOT));
    b.extend([member(HOVER), set_var("__h")]);
    b.extend(var(H));
    b.extend([op(PUSH_UNDEFINED), op(EQUALS2), Ins::Branch(BRT, END)]);
    b.extend(var(H));
    b.extend([member(VISIBLE), Ins::Branch(BRF, END)]);
    b.extend(hit_test(H));
    b.push(Ins::Branch(BRF, END));
    b.extend(is_undefined(H, ON_PRESS));
    b.push(Ins::Branch(BRT, RELEASE));
    b.push(op(PUSH_ZERO));
    b.extend(var(H));
    b.extend([
        Ins::Pool(CALL_NAMED_METHOD_POP, ON_PRESS),
        Ins::Branch(BRA, END),
    ]);
    b.push(Ins::Label(RELEASE));
    b.extend(is_undefined(H, ON_RELEASE));
    b.push(Ins::Branch(BRT, END));
    b.push(op(PUSH_ZERO));
    b.extend(var(H));
    b.push(Ins::Pool(CALL_NAMED_METHOD_POP, ON_RELEASE));
    // END: the end of the body (a branch may land on it, APT-CODE-7)
    b.push(Ins::Label(END));
    b
}

/// The whole Frame-0 action: once per movie (`_root.__opforMouseInit`), build the listener object
/// `__ml` and `Mouse.addListener(__ml)`.
pub fn program() -> Vec<Ins> {
    const SKIP: usize = 100;
    let mut s = vec![Ins::ConstantPool];
    s.extend(var(ROOT));
    s.extend([
        member(INIT),
        op(PUSH_TRUE),
        op(EQUALS2),
        Ins::Branch(BRT, SKIP),
    ]);
    s.extend(var(ROOT));
    s.extend([push(INIT), op(PUSH_TRUE), op(SET_MEMBER)]);
    s.extend([op(PUSH_ZERO), op(INIT_OBJECT), set_var("__ml")]);
    s.extend(var(ML));
    s.extend([
        push(ON_MOUSE_MOVE),
        Ins::Function(on_mouse_move()),
        op(SET_MEMBER),
    ]);
    s.extend(var(ML));
    s.extend([
        push(ON_MOUSE_DOWN),
        Ins::Function(on_mouse_down()),
        op(SET_MEMBER),
    ]);
    s.extend(var(ML));
    s.push(op(PUSH_ONE));
    s.extend(var(MOUSE));
    s.push(Ins::Pool(CALL_NAMED_METHOD_POP, ADD_LISTENER));
    s.extend([Ins::Label(SKIP), op(OP_END)]);
    s
}

/// Why [`inject`] did not give a movie back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectError {
    /// The resource is not a movie this injection applies to (no `.apt` / `.const`, bad tables).
    NotApplicable(String),
    /// The injection was built but failed its own check: nothing must be written.
    Invalid(String),
}

impl std::fmt::Display for InjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotApplicable(m) => write!(f, "not applicable: {m}"),
            Self::Invalid(m) => write!(f, "invalid mouse hit-test injection: {m}"),
        }
    }
}

/// What [`inject`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The movie had no injection; one was added (a new Frame-0 action).
    Added,
    /// An earlier, different injection was rewritten in place (or moved to the end of `.apt`).
    Replaced,
    /// The movie already holds this exact injection.
    Unchanged,
}

fn rd(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
}

fn put(b: &mut [u8], off: usize, v: u32) {
    b[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn cstr(b: &[u8], off: usize) -> Option<&[u8]> {
    let tail = b.get(off..)?;
    let n = tail.iter().position(|&x| x == 0)?;
    Some(&tail[..n])
}

fn na(m: impl Into<String>) -> InjectError {
    InjectError::NotApplicable(m.into())
}

fn u32of(v: usize) -> Result<u32, InjectError> {
    u32::try_from(v).map_err(|_| na(format!("offset {v:#x} past 4 GiB")))
}

/// An earlier injection found in Frame 0: the action item's offset, its code, and how far its
/// bytes run (code, strings and pool list).
struct Existing {
    item: usize,
    code: usize,
    end: usize,
}

/// Find an earlier injection among Frame 0's action items: a stream that starts with a
/// `ConstantPool` of 24 constants whose first two are `_root`, `__opforMouseInit`.
fn find_existing(
    apt: &[u8],
    cst: &[u8],
    items: &[u32],
    strings_of: impl Fn(&[u8], u32) -> Option<Vec<u8>>,
) -> Option<Existing> {
    for &it in items {
        let it = it as usize;
        if rd(apt, it)? != 1 {
            continue;
        }
        let code = rd(apt, it + 4)? as usize;
        if apt.get(code) != Some(&avm::OP_CONSTANT_POOL) {
            continue;
        }
        let o = (code + 4) & !3;
        let (n, list) = (rd(apt, o)? as usize, rd(apt, o + 4)? as usize);
        if n != STRINGS.len() {
            continue;
        }
        let g0 = rd(apt, list)?;
        let g1 = rd(apt, list + 4)?;
        if strings_of(cst, g0).as_deref() == Some(b"_root".as_slice())
            && strings_of(cst, g1).as_deref() == Some(b"__opforMouseInit".as_slice())
        {
            let end = if list > code { list + n * 4 } else { code };
            return Some(Existing {
                item: it,
                code,
                end,
            });
        }
    }
    None
}

/// Take an injection out again, leaving no injected byte in `.apt`: Frame 0 gets its original
/// item list back (the one the injection copied: its first items, found earlier in `.apt`), and
/// `.apt` is cut back to where the injection began (its item list was appended at the end). The
/// constants the injection interned stay in `.const` (unreferenced). `Ok(None)`: no injection.
pub fn remove(res_bytes: &[u8]) -> Result<Option<Vec<u8>>, InjectError> {
    let mut members = bigf::parse(res_bytes).map_err(na)?;
    let apt_idx = members
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".apt"))
        .ok_or_else(|| na("no .apt"))?;
    let const_idx = members
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".const"))
        .ok_or_else(|| na("no .const"))?;
    let cst = members[const_idx].data.clone();
    let mv_off = rd(&cst, 20).ok_or_else(|| na("truncated .const"))? as usize;
    let c_cnt = rd(&cst, 24).ok_or_else(|| na("truncated .const"))? as usize;
    let tbl_off = rd(&cst, 28).ok_or_else(|| na("truncated .const"))? as usize;
    let string_of = |c: &[u8], g: u32| -> Option<Vec<u8>> {
        let o = tbl_off + g as usize * 8;
        if g as usize >= c_cnt || rd(c, o)? != 1 {
            return None;
        }
        cstr(c, rd(c, o + 4)? as usize).map(<[u8]>::to_vec)
    };
    let apt = &mut members[apt_idx].data;
    let fp = rd(apt, mv_off + 12).ok_or_else(|| na("no frames"))? as usize;
    let ic = rd(apt, fp).ok_or_else(|| na("bad Frame 0"))? as usize;
    let ip = rd(apt, fp + 4).ok_or_else(|| na("bad Frame 0"))? as usize;
    let items: Vec<u32> = (0..ic).map(|i| rd(apt, ip + i * 4).unwrap_or(0)).collect();
    let Some(ex) = find_existing(apt, &cst, &items, string_of) else {
        return Ok(None);
    };
    // the injection's layout: [item list: old items + ours][our item {1, code}][code ...] at the end
    if ic == 0
        || items[ic - 1] as usize != ex.item
        || ex.item != ip + ic * 4
        || ex.code != ex.item + 8
    {
        return Err(InjectError::Invalid(
            "the injection is not the appended Frame-0 item; not removed".into(),
        ));
    }
    let old: Vec<u8> = items[..ic - 1]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let hits: Vec<usize> = if old.is_empty() {
        Vec::new()
    } else {
        (0..ip.saturating_sub(old.len()))
            .step_by(4)
            .filter(|&p| apt[p..p + old.len()] == old[..])
            .collect()
    };
    let at_end = ex.end >= apt.len() || apt[ex.end..].iter().all(|&b| b == 0);
    put(
        apt,
        fp,
        u32::try_from(ic - 1).map_err(|e| na(e.to_string()))?,
    );
    // where the kept part of `.apt` ends
    let keep = match (old.is_empty(), hits.as_slice()) {
        // the original list is still in the movie: Frame 0 points back at it
        (false, [p]) => {
            put(
                apt,
                fp + 4,
                u32::try_from(*p).map_err(|e| na(e.to_string()))?,
            );
            ip
        }
        // no original items: an empty Frame 0
        (true, _) => {
            put(apt, fp + 4, 0);
            ip
        }
        // the original list is gone (a writer that re-laid the movie out kept only the copy):
        // the copy's first items stay where they are; our item and everything after it go
        _ => ip + (ic - 1) * 4,
    };
    if at_end {
        apt.truncate(keep);
    } else {
        apt[keep..ex.end].fill(0);
    }
    Ok(Some(bigf::write(&members)))
}

/// Inject (or repair) the Frame-0 mouse hit-test in a little-endian (PC) `SwfMovie` `.res`.
///
/// A movie without an injection gets a new Frame-0 action item; a movie with an earlier one has
/// it rewritten in place when the new code fits, else appended and the item repointed. A movie
/// already holding this exact code is given back unchanged. The written stream is checked with
/// [`avm::check_stream`] before anything is returned.
pub fn inject(res_bytes: &[u8]) -> Result<(Vec<u8>, Outcome), InjectError> {
    let mut members = bigf::parse(res_bytes).map_err(na)?;
    let apt_idx = members
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".apt"))
        .ok_or_else(|| na("no .apt"))?;
    let const_idx = members
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".const"))
        .ok_or_else(|| na("no .const"))?;

    // .const: the movie offset, the constant table
    let cst = members[const_idx].data.clone();
    let mv_off = rd(&cst, 20).ok_or_else(|| na("truncated .const"))? as usize;
    let c_cnt = rd(&cst, 24).ok_or_else(|| na("truncated .const"))? as usize;
    let tbl_off = rd(&cst, 28).ok_or_else(|| na("truncated .const"))? as usize;
    if tbl_off + c_cnt * 8 > cst.len() {
        return Err(na("invalid .const table"));
    }
    let mut entries: Vec<(u32, u32)> = (0..c_cnt)
        .map(|i| {
            (
                rd(&cst, tbl_off + i * 8).unwrap_or(0),
                rd(&cst, tbl_off + i * 8 + 4).unwrap_or(0),
            )
        })
        .collect();
    let string_of = |c: &[u8], g: u32| -> Option<Vec<u8>> {
        let o = tbl_off + g as usize * 8;
        if g as usize >= c_cnt || rd(c, o)? != 1 {
            return None;
        }
        cstr(c, rd(c, o + 4)? as usize).map(<[u8]>::to_vec)
    };

    // .apt: Frame 0's item list
    let apt = members[apt_idx].data.clone();
    if mv_off + 16 > apt.len() {
        return Err(na("invalid Movie offset in .apt"));
    }
    let fp = rd(&apt, mv_off + 12).ok_or_else(|| na("no frames"))? as usize;
    let ic = rd(&apt, fp).ok_or_else(|| na("invalid Frame 0 table in .apt"))? as usize;
    let ip = rd(&apt, fp + 4).ok_or_else(|| na("invalid Frame 0 table in .apt"))? as usize;
    if ip + ic * 4 > apt.len() {
        return Err(na("invalid Frame 0 items in .apt"));
    }
    let items: Vec<u32> = (0..ic).map(|i| rd(&apt, ip + i * 4).unwrap_or(0)).collect();
    let existing = find_existing(&apt, &cst, &items, string_of);

    // intern the pool strings (existing ones are reused; the table is rewritten only when it grew)
    let mut cst = cst;
    let mut pool = [0u32; STRINGS.len()];
    let mut grew = false;
    for (k, s) in STRINGS.iter().enumerate() {
        let found = entries
            .iter()
            .position(|&(t, v)| t == 1 && cstr(&cst, v as usize) == Some(s.as_bytes()));
        pool[k] = match found {
            Some(i) => u32of(i)?,
            None => {
                let off = u32of(cst.len())?;
                cst.extend_from_slice(s.as_bytes());
                cst.push(0);
                entries.push((1, off));
                grew = true;
                u32of(entries.len() - 1)?
            }
        };
    }
    if grew {
        while !cst.len().is_multiple_of(4) {
            cst.push(0);
        }
        let new_tbl = u32of(cst.len())?;
        for (t, v) in &entries {
            cst.extend_from_slice(&t.to_le_bytes());
            cst.extend_from_slice(&v.to_le_bytes());
        }
        put(&mut cst, 24, u32of(entries.len())?);
        put(&mut cst, 28, new_tbl);
    }
    let nconst = entries.len();

    let prog = program();
    let mut apt = apt;
    let (code, outcome) = match existing {
        Some(ex) => {
            let asm = avm::assemble(&prog, ex.code, &pool).map_err(InjectError::Invalid)?;
            if apt.get(ex.code..ex.code + asm.bytes.len()) == Some(asm.bytes.as_slice()) && !grew {
                return Ok((res_bytes.to_vec(), Outcome::Unchanged));
            }
            if ex.code + asm.bytes.len() <= ex.end {
                apt[ex.code..ex.end].fill(0);
                apt[ex.code..ex.code + asm.bytes.len()].copy_from_slice(&asm.bytes);
                (ex.code, Outcome::Replaced)
            } else {
                // the new code does not fit the old space: append it and repoint the action item
                while !apt.len().is_multiple_of(4) {
                    apt.push(0);
                }
                let base = apt.len();
                let asm = avm::assemble(&prog, base, &pool).map_err(InjectError::Invalid)?;
                apt[ex.code..ex.end].fill(0);
                apt.extend_from_slice(&asm.bytes);
                put(&mut apt, ex.item + 4, u32of(base)?);
                (base, Outcome::Replaced)
            }
        }
        None => {
            // a new item list: the old items, then one Action item {1, P code}, then the code
            while !apt.len().is_multiple_of(4) {
                apt.push(0);
            }
            let new_ip = apt.len();
            let io = new_ip + (ic + 1) * 4;
            let base = io + 8;
            for &it in &items {
                apt.extend_from_slice(&it.to_le_bytes());
            }
            apt.extend_from_slice(&u32of(io)?.to_le_bytes());
            apt.extend_from_slice(&1u32.to_le_bytes());
            apt.extend_from_slice(&u32of(base)?.to_le_bytes());
            let asm = avm::assemble(&prog, base, &pool).map_err(InjectError::Invalid)?;
            apt.extend_from_slice(&asm.bytes);
            put(&mut apt, fp, u32of(ic + 1)?);
            put(&mut apt, fp + 4, u32of(new_ip)?);
            (base, Outcome::Added)
        }
    };
    avm::check_stream(&apt, code, nconst).map_err(InjectError::Invalid)?;
    members[apt_idx].data = apt;
    members[const_idx].data = cst;
    Ok((bigf::write(&members), outcome))
}

/// A minimal little-endian movie for tests: the movie character (type 9) with one frame holding
/// one background-colour item, a `.const` with the one string `_root`, an empty `.geo`.
#[doc(hidden)]
#[must_use]
pub fn sample_movie() -> Vec<u8> {
    let mut apt = b"Apt Data:74\x1A\0\0\0\0\0\0\0\0".to_vec(); // 20 bytes
    let mv = apt.len();
    apt.resize(mv + 60, 0);
    put(&mut apt, mv, 9);
    put(&mut apt, mv + 4, 0x0987_6543);
    put(&mut apt, mv + 8, 1);
    // frame table at 80: {1 item, P list at 88}; list: P item at 92; item: background colour
    let frames = apt.len();
    put(&mut apt, mv + 12, u32::try_from(frames).unwrap());
    apt.resize(frames + 8 + 4 + 8, 0);
    put(&mut apt, frames, 1);
    put(&mut apt, frames + 4, u32::try_from(frames + 8).unwrap());
    put(&mut apt, frames + 8, u32::try_from(frames + 12).unwrap());
    put(&mut apt, frames + 12, 5);
    put(&mut apt, frames + 16, 0xFF00_0000);

    let mut cst = b"Apt constant file\x1A\0\0".to_vec();
    cst.resize(32, 0);
    put(&mut cst, 20, u32::try_from(mv).unwrap());
    // one existing string constant: "_root"
    let s = cst.len();
    cst.extend_from_slice(b"_root\0\0\0");
    let tbl = cst.len();
    cst.extend_from_slice(&1u32.to_le_bytes());
    cst.extend_from_slice(&u32::try_from(s).unwrap().to_le_bytes());
    put(&mut cst, 24, 1);
    put(&mut cst, 28, u32::try_from(tbl).unwrap());
    bigf::write(&[
        BigfEntry {
            name: "t.apt".into(),
            data: apt,
        },
        BigfEntry {
            name: "t.const".into(),
            data: cst,
        },
        BigfEntry {
            name: "t.geo".into(),
            data: b"Apt PCGL geometry file\x1A\0\0\0\0\0\0\0\0\0".to_vec(),
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_movie() -> Vec<u8> {
        sample_movie()
    }

    fn frame0_code(res: &[u8]) -> (Vec<u8>, usize, usize) {
        let m = bigf::parse(res).unwrap();
        let apt = m[0].data.clone();
        let cst = &m[1].data;
        let mv = rd(cst, 20).unwrap() as usize;
        let fp = rd(&apt, mv + 12).unwrap() as usize;
        let ic = rd(&apt, fp).unwrap() as usize;
        let ip = rd(&apt, fp + 4).unwrap() as usize;
        let last = rd(&apt, ip + (ic - 1) * 4).unwrap() as usize;
        assert_eq!(rd(&apt, last), Some(1));
        let code = rd(&apt, last + 4).unwrap() as usize;
        (apt, code, rd(cst, 24).unwrap() as usize)
    }

    #[test]
    fn remove_gives_the_original_apt_back() {
        let movie = tiny_movie();
        let (once, _) = inject(&movie).unwrap();
        let back = remove(&once).unwrap().unwrap();
        let a = bigf::parse(&movie).unwrap();
        let b = bigf::parse(&back).unwrap();
        assert_eq!(b[0].data, a[0].data, ".apt is the original again");
        assert_eq!(remove(&back).unwrap(), None, "nothing left to remove");
        // the 34dd233 injection comes out the same way
        let old = old_inject(&movie);
        let back_old = remove(&old).unwrap().unwrap();
        assert_eq!(bigf::parse(&back_old).unwrap()[0].data, a[0].data);
    }

    /// A movie re-laid out after the injection keeps only the copied item list (BFBC1's settings,
    /// main_root): the copy stays, our item and code go.
    #[test]
    fn remove_keeps_the_copied_list_when_the_original_is_gone() {
        let movie = tiny_movie();
        let (once, _) = inject(&movie).unwrap();
        let mut m = bigf::parse(&once).unwrap();
        let (apt, code, _) = frame0_code(&once);
        let mv = rd(&m[1].data, 20).unwrap() as usize;
        let fp = rd(&apt, mv + 12).unwrap() as usize;
        let ip = rd(&apt, fp + 4).unwrap() as usize;
        let first = rd(&apt, ip).unwrap();
        // wipe the original list (the one word that equals the copy's first item)
        let orig_list = (0..ip)
            .step_by(4)
            .find(|&p| rd(&apt, p) == Some(first))
            .unwrap();
        m[0].data[orig_list..orig_list + 4].copy_from_slice(&0u32.to_le_bytes());
        let relaid = bigf::write(&m);
        let back = remove(&relaid).unwrap().unwrap();
        let b = bigf::parse(&back).unwrap();
        let bapt = &b[0].data;
        assert_eq!(rd(bapt, fp), Some(1), "one item left");
        assert_eq!(
            rd(bapt, fp + 4),
            Some(u32::try_from(ip).unwrap()),
            "the copy stays"
        );
        assert_eq!(rd(bapt, ip), Some(first));
        assert_eq!(bapt.len(), ip + 4, "our item and code are cut");
        assert!(code > bapt.len());
        assert_eq!(remove(&back).unwrap(), None);
    }

    #[test]
    fn program_assembles_and_checks() {
        let asm = avm::assemble(&program(), 0x1000, &[0; 24]).unwrap();
        let mut apt = vec![0u8; 0x1000];
        apt.extend_from_slice(&asm.bytes);
        let st = avm::check_stream(&apt, 0x1000, 24).unwrap();
        assert_eq!(st.functions, 2);
    }

    /// `OPFOR_DUMP_MOUSE_BLOB=<file>`: write the program assembled at 0 (for a disassembly diff).
    #[test]
    fn dump_for_review() {
        if let Some(p) = std::env::var_os("OPFOR_DUMP_MOUSE_BLOB") {
            let asm = avm::assemble(&program(), 0, &[0; 24]).unwrap();
            std::fs::write(p, &asm.bytes).unwrap();
        }
    }

    #[test]
    fn function_bodies_hold_no_end() {
        // decode each function body: an End only at the top level
        let asm = avm::assemble(&program(), 0, &[0; 24]).unwrap();
        let code = &asm.bytes[..asm.code_end];
        assert_eq!(code.last(), Some(&OP_END));
        let st = avm::check_stream(&asm.bytes, 0, 24).unwrap();
        assert!(st.instructions > 100);
    }

    #[test]
    fn inject_adds_then_is_idempotent() {
        let movie = tiny_movie();
        let (once, o1) = inject(&movie).unwrap();
        assert_eq!(o1, Outcome::Added);
        let (apt, code, n) = frame0_code(&once);
        avm::check_stream(&apt, code, n).unwrap();
        // "_root" reused, 23 new constants
        assert_eq!(n, 24);
        let (twice, o2) = inject(&once).unwrap();
        assert_eq!(o2, Outcome::Unchanged);
        assert_eq!(twice, once);
    }

    /// battlefield-opfor 34dd233's hand-assembled payload (483 bytes of code ending each function
    /// body with an End, 41 bytes of strings; 11 offsets relative to the code) - OPFOR's own byte
    /// code, kept as the fixture of the broken injection that [`inject`] must replace.
    const OLD_BLOB_34DD233: [u8; 524] = [
        0x88, 0x00, 0x00, 0x00, 0x18, 0x00, 0x00, 0x00, 0xa4, 0x3f, 0x06, 0x00, 0xa2, 0x00, 0x1c,
        0xaf, 0x01, 0x73, 0x49, 0x9d, 0xcd, 0x01, 0x00, 0x00, 0xa2, 0x00, 0x1c, 0xa2, 0x01, 0x73,
        0x4f, 0x59, 0x43, 0xa6, 0x00, 0x00, 0x9f, 0x3f, 0x06, 0x00, 0xa2, 0x11, 0x1c, 0xa2, 0x05,
        0x9b, 0x00, 0x00, 0x9e, 0x3f, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x0a, 0x01, 0x00, 0x00, 0x32, 0x54, 0x76, 0x98, 0x78, 0x56, 0x34, 0x12, 0xa2, 0x00, 0x1c,
        0x55, 0x4c, 0x5b, 0x49, 0x9d, 0xfc, 0x00, 0x00, 0x00, 0xa6, 0x00, 0x00, 0x00, 0x9a, 0x3f,
        0x06, 0x00, 0xa2, 0x00, 0x1c, 0xa2, 0x12, 0x1c, 0x4e, 0xa6, 0x96, 0x3f, 0x06, 0x00, 0xa2,
        0x13, 0x1c, 0xaf, 0x0b, 0xa6, 0x00, 0x00, 0x90, 0x3f, 0x06, 0x00, 0xa2, 0x14, 0x1c, 0x5c,
        0x49, 0x9d, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0xa2, 0x13, 0x1c, 0xaf, 0x0d, 0x5c, 0x49,
        0x9d, 0x74, 0x00, 0x00, 0x00, 0x59, 0xa6, 0x00, 0x00, 0x8c, 0x3f, 0x06, 0x00, 0xa2, 0x15,
        0x1c, 0xa2, 0x14, 0x1c, 0xaf, 0x0c, 0x48, 0xb8, 0x00, 0x00, 0xa8, 0xff, 0xff, 0xff, 0xa2,
        0x14, 0x1c, 0xa2, 0x15, 0x1c, 0x4e, 0xa6, 0x87, 0x3f, 0x06, 0x00, 0xa2, 0x16, 0x1c, 0xaf,
        0x09, 0xb8, 0x00, 0x00, 0x30, 0x00, 0x00, 0x00, 0x73, 0xa2, 0x00, 0x1c, 0xaf, 0x08, 0xa2,
        0x00, 0x1c, 0xaf, 0x07, 0xb5, 0x03, 0xa2, 0x16, 0x1c, 0xb3, 0x0a, 0xb8, 0x00, 0x18, 0x00,
        0x00, 0x00, 0xa2, 0x15, 0x1c, 0x5a, 0xa2, 0x13, 0x1c, 0xb2, 0x0d, 0xa2, 0x00, 0x1c, 0xa2,
        0x02, 0xa2, 0x16, 0x1c, 0x4f, 0x99, 0x00, 0x53, 0x00, 0x00, 0x00, 0xa2, 0x15, 0x1c, 0x50,
        0xa6, 0x00, 0x00, 0x00, 0x83, 0x3f, 0x06, 0x00, 0x99, 0x00, 0x00, 0x00, 0x94, 0xff, 0xff,
        0xff, 0xa2, 0x13, 0x1c, 0xaf, 0x09, 0xb8, 0x00, 0x00, 0x40, 0xff, 0xff, 0xff, 0xa2, 0x13,
        0x1c, 0xaf, 0x0e, 0x5c, 0x49, 0x9d, 0x34, 0xff, 0xff, 0xff, 0x73, 0xa2, 0x00, 0x1c, 0xaf,
        0x08, 0xa2, 0x00, 0x1c, 0xaf, 0x07, 0xb5, 0x03, 0xa2, 0x13, 0x1c, 0xb3, 0x0a, 0xb8, 0x00,
        0x1c, 0xff, 0xff, 0xff, 0x59, 0xa2, 0x13, 0x1c, 0xb2, 0x0e, 0xa2, 0x00, 0x1c, 0xa2, 0x02,
        0xa2, 0x13, 0x1c, 0x4f, 0x4c, 0x5b, 0x49, 0x9d, 0x00, 0x08, 0x00, 0x00, 0x00, 0x17, 0x99,
        0x00, 0x00, 0xef, 0xff, 0xff, 0xff, 0x17, 0x00, 0x4f, 0xa2, 0x11, 0x1c, 0xa2, 0x06, 0x9b,
        0x00, 0x00, 0x00, 0x82, 0x3f, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x67, 0x00, 0x00, 0x00, 0x32, 0x54, 0x76, 0x98, 0x78, 0x56, 0x34, 0x12, 0xa2, 0x00, 0x1c,
        0xaf, 0x02, 0xa6, 0x00, 0x00, 0x7e, 0x3f, 0x06, 0x00, 0xa2, 0x17, 0x1c, 0x5c, 0x49, 0x9d,
        0x00, 0x00, 0x4e, 0x00, 0x00, 0x00, 0xa2, 0x17, 0x1c, 0xaf, 0x09, 0xb8, 0x00, 0x00, 0x42,
        0x00, 0x00, 0x00, 0x73, 0xa2, 0x00, 0x1c, 0xaf, 0x08, 0xa2, 0x00, 0x1c, 0xaf, 0x07, 0xb5,
        0x03, 0xa2, 0x17, 0x1c, 0xb3, 0x0a, 0xb8, 0x00, 0x2a, 0x00, 0x00, 0x00, 0xa2, 0x17, 0x1c,
        0xaf, 0x0f, 0x5c, 0x49, 0x9d, 0x0c, 0x00, 0x00, 0x00, 0x59, 0xa2, 0x17, 0x1c, 0xb2, 0x0f,
        0x99, 0x00, 0x12, 0x00, 0x00, 0x00, 0xa2, 0x17, 0x1c, 0xaf, 0x10, 0x5c, 0x49, 0x9d, 0x06,
        0x00, 0x00, 0x00, 0x59, 0xa2, 0x17, 0x1c, 0xb2, 0x10, 0x00, 0x4f, 0xa2, 0x11, 0x1c, 0x5a,
        0xa2, 0x03, 0x1c, 0xb2, 0x04, 0x00, 0x5f, 0x5f, 0x68, 0x00, 0x00, 0x5f, 0x5f, 0x69, 0x00,
        0x5f, 0x5f, 0x69, 0x74, 0x00, 0x5f, 0x5f, 0x69, 0x00, 0x5f, 0x5f, 0x61, 0x72, 0x72, 0x00,
        0x5f, 0x5f, 0x63, 0x00, 0x5f, 0x5f, 0x6b, 0x00, 0x00, 0x5f, 0x5f, 0x6d, 0x6c, 0x00,
    ];
    const OLD_RELOCS_34DD233: [(usize, u32); 11] = [
        (8, 524),
        (36, 519),
        (48, 518),
        (88, 514),
        (100, 510),
        (112, 504),
        (144, 500),
        (172, 495),
        (244, 491),
        (348, 490),
        (380, 486),
    ];

    /// 34dd233's `inject_apt_mouse_hittest`, as it wrote movies (the strings interned the same way).
    fn old_inject(res: &[u8]) -> Vec<u8> {
        let mut m = bigf::parse(res).unwrap();
        let cst = &mut m[1].data;
        let mv = rd(cst, 20).unwrap() as usize;
        let n = rd(cst, 24).unwrap() as usize;
        let tbl = rd(cst, 28).unwrap() as usize;
        let mut entries: Vec<(u32, u32)> = (0..n)
            .map(|i| {
                (
                    rd(cst, tbl + i * 8).unwrap(),
                    rd(cst, tbl + i * 8 + 4).unwrap(),
                )
            })
            .collect();
        let mut pool = [0u32; 24];
        for (k, s) in STRINGS.iter().enumerate() {
            if let Some(i) = entries
                .iter()
                .position(|&(t, v)| t == 1 && cstr(cst, v as usize) == Some(s.as_bytes()))
            {
                pool[k] = i as u32;
            } else {
                let off = cst.len() as u32;
                cst.extend_from_slice(s.as_bytes());
                cst.push(0);
                entries.push((1, off));
                pool[k] = (entries.len() - 1) as u32;
            }
        }
        while !cst.len().is_multiple_of(4) {
            cst.push(0);
        }
        let nt = cst.len() as u32;
        for (t, v) in &entries {
            cst.extend_from_slice(&t.to_le_bytes());
            cst.extend_from_slice(&v.to_le_bytes());
        }
        put(cst, 24, entries.len() as u32);
        put(cst, 28, nt);
        let apt = &mut m[0].data;
        let fp = rd(apt, mv + 12).unwrap() as usize;
        let ic = rd(apt, fp).unwrap() as usize;
        let ip = rd(apt, fp + 4).unwrap() as usize;
        let items: Vec<u32> = (0..ic).map(|i| rd(apt, ip + i * 4).unwrap()).collect();
        while !apt.len().is_multiple_of(4) {
            apt.push(0);
        }
        let new_ip = apt.len() as u32;
        let io = new_ip + ((ic + 1) * 4) as u32;
        let ao = io + 8;
        for it in &items {
            apt.extend_from_slice(&it.to_le_bytes());
        }
        apt.extend_from_slice(&io.to_le_bytes());
        apt.extend_from_slice(&1u32.to_le_bytes());
        apt.extend_from_slice(&ao.to_le_bytes());
        let mut blob = OLD_BLOB_34DD233;
        for &(off, rel) in &OLD_RELOCS_34DD233 {
            put(&mut blob, off, ao + rel);
        }
        apt.extend_from_slice(&blob);
        for g in pool {
            apt.extend_from_slice(&g.to_le_bytes());
        }
        put(apt, fp, (ic + 1) as u32);
        put(apt, fp + 4, new_ip);
        bigf::write(&m)
    }

    #[test]
    fn the_34dd233_injection_fails_and_is_replaced_in_place() {
        let old = old_inject(&tiny_movie());
        let (apt, code, n) = frame0_code(&old);
        let e = avm::check_stream(&apt, code, n).unwrap_err();
        assert!(e.starts_with("end-in-function"), "{e}");
        let (fixed, o) = inject(&old).unwrap();
        assert_eq!(o, Outcome::Replaced);
        let (apt2, code2, n2) = frame0_code(&fixed);
        assert_eq!(code2, code, "rewritten in place");
        assert_eq!(n2, n, "no constant added");
        assert_eq!(apt2.len(), apt.len(), ".apt did not grow");
        avm::check_stream(&apt2, code2, n2).unwrap();
        let (again, o2) = inject(&fixed).unwrap();
        assert_eq!(o2, Outcome::Unchanged);
        assert_eq!(again, fixed);
    }

    /// An injection whose End was written over a body's last byte must be recognised and replaced.
    #[test]
    fn inject_replaces_a_broken_earlier_injection() {
        let movie = tiny_movie();
        let (good, _) = inject(&movie).unwrap();
        let (mut apt, code, n) = frame0_code(&good);
        // break it: an End written on the first function body's last byte
        let pos = (code..apt.len())
            .find(|&p| {
                apt[p] == avm::OP_DEFINE_FUNCTION
                    && rd(&apt, ((p + 4) & !3) + 16) == Some(0x9876_5432)
            })
            .unwrap();
        let fo = (pos + 4) & !3;
        let size = rd(&apt, fo + 12).unwrap() as usize;
        let body = fo + 24;
        apt[body + size - 1] = OP_END;
        assert!(
            avm::check_stream(&apt, code, n)
                .unwrap_err()
                .starts_with("end-in-function")
        );
        let mut m = bigf::parse(&good).unwrap();
        m[0].data = apt;
        let broken = bigf::write(&m);
        let (fixed, o) = inject(&broken).unwrap();
        assert_eq!(o, Outcome::Replaced);
        let (apt2, code2, n2) = frame0_code(&fixed);
        assert_eq!(code2, code);
        avm::check_stream(&apt2, code2, n2).unwrap();
        assert_eq!(fixed, good);
    }
}
