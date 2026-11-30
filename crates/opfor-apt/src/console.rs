//! The console-call rewrite pass and its gate (round XBM1): every FSCommand a console menu (BFBC1's or BF1943's Xbox
//! movies, byte order already swapped) sends is found, looked up in the game's route table, and either kept (the PC
//! engine has the command, or the host serves it), renamed to its PC / offline equivalent, or dropped (Xbox Live,
//! party, marketplace, storage, gamer card: the console-menu ruling of 2026-11-27) by retargeting it to
//! `consoleTrace`, a command the PC engine's table knows (id 0x8C) and no handler acts on.
//!
//! How a console movie sends a command, and so what the pass finds:
//! - a literal `"FSCommand:<name>"` string, pushed (inline `EA_PushString`, a pool constant, a `PushData` entry) and
//!   sent by `GetURL2`, or inline in `GetURL`;
//! - through a proxy function (BF1943's `_root.fscommandProxy(name, args)`, defined in its main_root as
//!   `getURL("FSCommand:" + name, args)`): the command name is the call's first argument, a string constant.
//!
//! A small abstract stack over each stream (and each function body) resolves the pushed strings; a value the stack
//! cannot follow (a branch target, an opcode it does not model) clears it, so a site is either resolved exactly or
//! reported as dynamic, never guessed.
//!
//! Every edit is append-only and offset-preserving (spec APT-CODE rules, `docs/engine/menus-apt.md`): a new string
//! is appended to its member on a 4-byte boundary and one pointer word (an inline operand in `.apt`, a constant's
//! value in `.const`) or one `PushData` / `ConstantPool` list entry is repointed; a new constant is added by
//! appending a copy of the `.const` entry table with one more entry and repointing the header's count and table
//! offset, so every existing constant keeps its index and value. A pool slot is repointed only when every use of that
//! slot is the same command's push.

use std::collections::{BTreeMap, BTreeSet};

use crate::avm;
use crate::bigf::BigfEntry;
use crate::movie::{self, ConstTable, cstr, rd32};

/// The URL prefix of an FSCommand.
pub const PREFIX: &str = "FSCommand:";
/// The command a dropped call is retargeted to: in the PC engine's name table (id 0x8C) with no handler case.
pub const DROP_TARGET: &str = "consoleTrace";

/// What the rewrite pass does with one console command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// The PC engine has a case for it under the same name: sent unchanged.
    Pass,
    /// Sent unchanged; the host serves it (the round named: XBM2 registry, XBM3 profile, XBM4 lists, HK4 3D glue,
    /// LV1 sign-in answers).
    Host(String),
    /// Kept by the user's ruling (ownership checks, achievements, quick match): sent unchanged, never edited.
    Keep(String),
    /// Renamed at conversion to its PC equivalent.
    Rename(String),
    /// Removed: retargeted to [`DROP_TARGET`] (Xbox-only service or excluded content).
    Drop(String),
}

impl Route {
    fn kind(&self) -> &'static str {
        match self {
            Route::Pass => "pass",
            Route::Host(_) => "host",
            Route::Keep(_) => "keep",
            Route::Rename(_) => "rename",
            Route::Drop(_) => "drop",
        }
    }
}

/// A game's route table and the dynamic sites it accepts.
#[derive(Debug, Clone, Default)]
pub struct Table {
    pub game: String,
    pub routes: BTreeMap<String, (Route, String)>,
    /// Proxy function names whose first argument is a command name.
    pub proxies: BTreeSet<String>,
    /// `movie -> count`: sends whose command is not a constant (a proxy's own `"FSCommand:" + name`, a debug
    /// menu's), accepted exactly that many times in that movie.
    pub dynamic: BTreeMap<String, usize>,
    /// `(movie, command)`: sends left in the movie for the host registry (XBM2) to drop or rename at run time.
    pub deferred: BTreeSet<(String, String)>,
}

impl Table {
    /// Parse a route file: `#` comments; `game <name>`; `proxy <function>`; `dynamic <movie> <count>  # why`;
    /// `defer <movie> <command>  # why` (a send the movie cannot address a retarget for, left to the host registry);
    /// `<command> pass|host <round>|keep <why>|rename <new>|drop <why>  # evidence`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut t = Table::default();
        for (n, raw) in text.lines().enumerate() {
            let (body, note) = raw.split_once('#').unwrap_or((raw, ""));
            let w: Vec<&str> = body.split_whitespace().collect();
            if w.is_empty() {
                continue;
            }
            let bad = || format!("route line {}: `{}`", n + 1, raw.trim());
            let arg = || w.get(2).map(|s| (*s).to_string()).ok_or_else(bad);
            match w[0] {
                "game" => t.game = arg_at(&w, 1).ok_or_else(bad)?,
                "proxy" => {
                    t.proxies.insert(arg_at(&w, 1).ok_or_else(bad)?);
                }
                "defer" => {
                    t.deferred.insert((
                        arg_at(&w, 1).ok_or_else(bad)?,
                        arg_at(&w, 2).ok_or_else(bad)?,
                    ));
                }
                "dynamic" => {
                    let c = w.get(2).and_then(|s| s.parse().ok()).ok_or_else(bad)?;
                    t.dynamic.insert(arg_at(&w, 1).ok_or_else(bad)?, c);
                }
                name => {
                    let route = match *w.get(1).ok_or_else(bad)? {
                        "pass" => Route::Pass,
                        "host" => Route::Host(arg()?),
                        "keep" => Route::Keep(arg()?),
                        "rename" => Route::Rename(arg()?),
                        "drop" => Route::Drop(arg()?),
                        _ => return Err(bad()),
                    };
                    if t.routes
                        .insert(name.to_string(), (route, note.trim().to_string()))
                        .is_some()
                    {
                        return Err(format!("route line {}: {name} routed twice", n + 1));
                    }
                }
            }
        }
        if t.game.is_empty() {
            return Err("route file: no `game` line".into());
        }
        Ok(t)
    }

    /// The command a route sends after the pass (`None` for a route that is not edited).
    #[must_use]
    pub fn new_name(&self, name: &str) -> Option<&str> {
        match self.routes.get(name).map(|r| &r.0) {
            Some(Route::Rename(to)) => Some(to),
            Some(Route::Drop(_)) => Some(DROP_TARGET),
            _ => None,
        }
    }
}

fn arg_at(w: &[&str], i: usize) -> Option<String> {
    w.get(i).map(|s| (*s).to_string())
}

/// Where a pushed string came from: the word or entry an edit repoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Src {
    /// An inline string operand: the pointer word at this `.apt` offset.
    Inline(usize),
    /// A pool form at `.apt` offset `at` (`EA_PushConstant`, or `EA_PushWordConstant` when `wide`): the
    /// `ConstantPool` list at `list`, slot `slot` (global constant `g`).
    Pool {
        at: usize,
        wide: bool,
        list: usize,
        slot: usize,
        g: usize,
    },
    /// A `PushData` list entry at this `.apt` offset (global constant `g`).
    Data { entry: usize, g: usize },
}

impl Src {
    fn global(self) -> Option<usize> {
        match self {
            Src::Inline(_) => None,
            Src::Pool { g, .. } | Src::Data { g, .. } => Some(g),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum V {
    Str(String, Option<Src>),
    Num(f64),
    Other,
}

/// How a command was sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    /// `GetURL` / `GetURL2` with a literal `"FSCommand:<name>"`.
    Url,
    /// A proxy call whose first argument is the name.
    Proxy,
}

/// One send of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// The instruction (`GetURL*` or the call) in `.apt`.
    pub at: usize,
    pub name: String,
    pub via: Via,
    pub src: Option<Src>,
}

/// What the scan of one movie found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    pub streams: usize,
    pub functions: usize,
    pub instructions: usize,
    pub sites: Vec<Site>,
    /// Sends whose command is not a constant: `(at, what)`.
    pub dynamic: Vec<(usize, String)>,
    /// Every resolved string a push or a named call reads: keyed by the instruction (pool and inline forms) or by
    /// the `PushData` list entry.
    pub values: BTreeMap<usize, String>,
    /// The `ConstantPool` instructions: list -> the operand offsets (count word; the list pointer follows).
    pub cpools: BTreeMap<usize, Vec<usize>>,
    /// The bytes an edit may change: pool-form index bytes, `ConstantPool` operand words, `PushData` list entries,
    /// inline string operand words.
    pub editable: BTreeSet<usize>,
    /// Constants and inline strings of the form `"FSCommand:<name>"`, wherever they are (names).
    pub mentions: BTreeSet<String>,
}

struct Scanner<'a> {
    apt: &'a [u8],
    cst: &'a [u8],
    table: &'a ConstTable,
    proxies: &'a BTreeSet<String>,
    scan: Scan,
}

fn align4(v: usize) -> usize {
    (v + 3) & !3
}

impl Scanner<'_> {
    fn r(&self, at: usize) -> Result<usize, String> {
        rd32(self.apt, at)
            .map(|v| v as usize)
            .ok_or_else(|| format!("operand at {at:#x} past .apt"))
    }

    fn konst(&self, g: usize, src: Src) -> V {
        match self.table.entries.get(g) {
            Some(&(1, v)) => {
                cstr(self.cst, v as usize).map_or(V::Other, |s| V::Str(s.to_string(), Some(src)))
            }
            _ => V::Other,
        }
    }

    fn note_mention(&mut self, s: &str) {
        if let Some(n) = s.strip_prefix(PREFIX)
            && !n.is_empty()
        {
            self.scan.mentions.insert(n.to_string());
        }
    }

    /// One stream (`limit` None: top level, ends at End; else a body `[start, limit)`), with the pool list it
    /// inherits.
    #[allow(clippy::too_many_lines)]
    fn stream(
        &mut self,
        start: usize,
        limit: Option<usize>,
        mut pool: Option<(usize, usize)>,
    ) -> Result<(), String> {
        // pass 1: branch targets (the stack is unknown there)
        let mut targets = BTreeSet::new();
        let mut p = start;
        while limit.is_none_or(|e| p < e) {
            let op = *self.apt.get(p).ok_or("stream past .apt")?;
            if op == avm::OP_END && limit.is_none() {
                break;
            }
            let (next, target) = self.step(p, op)?;
            if let Some(t) = target {
                targets.insert(t);
            }
            p = next;
        }
        // pass 2: the abstract stack
        let mut st: Vec<V> = Vec::new();
        let mut p = start;
        while limit.is_none_or(|e| p < e) {
            if targets.contains(&p) {
                st.clear();
            }
            let op = self.apt[p];
            if op == avm::OP_END && limit.is_none() {
                break;
            }
            self.scan.instructions += 1;
            let (next, _) = self.step(p, op)?;
            let q = p + 1;
            let pop = |st: &mut Vec<V>, n: usize| {
                for _ in 0..n {
                    st.pop();
                }
            };
            match op {
                // pushes of one value
                0xA1 => {
                    let o = align4(q);
                    let s = cstr(self.apt, self.r(o)?).unwrap_or("").to_string();
                    self.note_mention(&s);
                    self.scan.editable.extend(o..o + 4);
                    self.scan.values.insert(p, s.clone());
                    st.push(V::Str(s, Some(Src::Inline(o))));
                }
                0xA2 | 0xA3 => {
                    let slot = if op == 0xA2 {
                        usize::from(self.apt[q])
                    } else {
                        usize::from(u16::from_le_bytes([self.apt[q], self.apt[q + 1]]))
                    };
                    self.scan.editable.insert(q);
                    if op == 0xA3 {
                        self.scan.editable.insert(q + 1);
                    }
                    match pool {
                        Some((list, n)) if slot < n => {
                            let g = self.r(list + 4 * slot)?;
                            let v = self.konst(
                                g,
                                Src::Pool {
                                    at: p,
                                    wide: op == 0xA3,
                                    list,
                                    slot,
                                    g,
                                },
                            );
                            if let V::Str(t, _) = &v {
                                self.scan.values.insert(p, t.clone());
                            }
                            st.push(v);
                        }
                        _ => st.push(V::Other),
                    }
                }
                0xB5 => st.push(V::Num(f64::from(self.apt[q] as i8))),
                0xB6 => st.push(V::Num(f64::from(i16::from_le_bytes([
                    self.apt[q],
                    self.apt[q + 1],
                ])))),
                0xB7 => st.push(V::Num(f64::from(i32::from_le_bytes([
                    self.apt[q],
                    self.apt[q + 1],
                    self.apt[q + 2],
                    self.apt[q + 3],
                ])))),
                0x59 => st.push(V::Num(0.0)),
                0x5A => st.push(V::Num(1.0)),
                0xB4 | 0xB9 | 0x56 | 0x57 | 0x73 | 0x74 | 0x75 | 0x76 | 0x70 | 0x71 | 0xA4
                | 0xAE => st.push(V::Other),
                0x96 => {
                    let o = align4(q);
                    let (n, list) = (self.r(o)?, self.r(o + 4)?);
                    for k in 0..n {
                        let entry = list + 4 * k;
                        let g = self.r(entry)?;
                        self.scan.editable.extend(entry..entry + 4);
                        if let Some(t) = self.table.string(self.cst, g) {
                            self.scan.values.insert(entry, t.to_string());
                        }
                        let v = match self.table.entries.get(g) {
                            Some(&(1, _)) => self.konst(g, Src::Data { entry, g }),
                            // integers in a PushData list (type 5 in DICE's files) and other kinds
                            Some(&(5, v)) => V::Num(f64::from(v as i32)),
                            _ => V::Other,
                        };
                        st.push(v);
                    }
                }
                // one in, one out
                0x1C | 0xA5 | 0xAF | 0x12 | 0x18 | 0x44 | 0x4A | 0x4B | 0x50 | 0x51 => {
                    pop(&mut st, 1);
                    st.push(V::Other);
                }
                0x4C => {
                    let top = st.last().cloned().unwrap_or(V::Other);
                    st.push(top);
                }
                0x17 => pop(&mut st, 1),
                0x47 | 0x21 => {
                    let b = st.pop();
                    let a = st.pop();
                    st.push(match (a, b) {
                        (Some(V::Str(a, _)), Some(V::Str(b, _))) => V::Str(a + &b, None),
                        (Some(V::Str(a, _)), _) if a == PREFIX => V::Str(a, None),
                        _ => V::Other,
                    });
                }
                0x4E | 0x0A..=0x11 | 0x13 | 0x29 | 0x3F | 0x48 | 0x49 | 0x60..=0x68 => {
                    pop(&mut st, 2);
                    st.push(V::Other);
                }
                0x9A => {
                    let url = st.len().checked_sub(2).and_then(|i| st.get(i)).cloned();
                    self.url_site(p, url);
                    pop(&mut st, 2);
                }
                0x83 => {
                    let o = align4(q);
                    let s = cstr(self.apt, self.r(o)?).unwrap_or("").to_string();
                    self.scan.editable.extend(o..o + 4);
                    self.scan.values.insert(p, s.clone());
                    self.url_site(p, Some(V::Str(s, Some(Src::Inline(o)))));
                }
                // calls: (name on the stack?, object on the stack?, pushes a result?)
                0x3D | 0x52 | 0x5D | 0xB0..=0xB3 => {
                    let (named, method, result) = match op {
                        0x3D => (false, false, true),
                        0x52 => (false, true, true),
                        0x5D => (false, true, false),
                        0xB0 => (true, false, false),
                        0xB1 => (true, false, true),
                        0xB2 => (true, true, false),
                        _ => (true, true, true),
                    };
                    let mut depth = 0usize;
                    let fname = if named {
                        let slot = usize::from(self.apt[q]);
                        match pool {
                            Some((list, n)) if slot < n => {
                                let g = self.r(list + 4 * slot)?;
                                let name = self.table.string(self.cst, g).map(str::to_string);
                                if let Some(t) = &name {
                                    self.scan.values.insert(p, t.clone());
                                }
                                name
                            }
                            _ => None,
                        }
                    } else {
                        depth += 1;
                        match st.last() {
                            Some(V::Str(s, _)) => Some(s.clone()),
                            _ => None,
                        }
                    };
                    if method {
                        depth += 1;
                    }
                    let argc_at = st.len().checked_sub(depth + 1);
                    let argc = argc_at.and_then(|i| st.get(i)).cloned();
                    let is_proxy = fname.as_ref().is_some_and(|f| self.proxies.contains(f));
                    if is_proxy {
                        let first = argc_at
                            .and_then(|i| i.checked_sub(1))
                            .and_then(|i| st.get(i));
                        match (first, &argc) {
                            (Some(V::Str(name, src)), Some(V::Num(c))) if *c >= 1.0 => {
                                self.scan.sites.push(Site {
                                    at: p,
                                    name: name.clone(),
                                    via: Via::Proxy,
                                    src: *src,
                                });
                            }
                            _ => self.scan.dynamic.push((
                                p,
                                format!(
                                    "{} call with a non-constant command",
                                    fname.unwrap_or_default()
                                ),
                            )),
                        }
                    }
                    match argc {
                        Some(V::Num(c)) if c >= 0.0 && argc_at.is_some() => {
                            st.truncate(argc_at.unwrap_or(0).saturating_sub(c as usize));
                            if result {
                                st.push(V::Other);
                            }
                        }
                        _ => st.clear(),
                    }
                }
                avm::OP_CONSTANT_POOL => {
                    let o = align4(q);
                    pool = Some((self.r(o + 4)?, self.r(o)?));
                    self.scan.cpools.entry(self.r(o + 4)?).or_default().push(o);
                    self.scan.editable.extend(o..o + 8);
                    st.clear();
                }
                avm::OP_DEFINE_FUNCTION | avm::OP_DEFINE_FUNCTION2 => {
                    let o = align4(q);
                    let (size_at, body) = if op == avm::OP_DEFINE_FUNCTION {
                        (o + 12, o + 24)
                    } else {
                        (o + 16, o + 28)
                    };
                    let size = self.r(size_at)?;
                    self.scan.functions += 1;
                    self.stream(body, Some(body + size), pool)?;
                    // a function definition pushes the function when it is anonymous; the stack is not followed
                    st.clear();
                }
                _ => st.clear(),
            }
            p = next;
        }
        Ok(())
    }

    fn url_site(&mut self, at: usize, url: Option<V>) {
        match url {
            Some(V::Str(s, src)) if s.starts_with(PREFIX) && src.is_some() => {
                let name = s[PREFIX.len()..].to_string();
                self.scan.sites.push(Site {
                    at,
                    name,
                    via: Via::Url,
                    src,
                });
            }
            Some(V::Str(s, _)) if !s.starts_with(PREFIX) && !PREFIX.starts_with(&s) => {}
            Some(V::Str(s, None)) if s == PREFIX => self
                .scan
                .dynamic
                .push((at, "\"FSCommand:\" + a non-constant name".into())),
            Some(V::Str(s, None)) => self.scan.dynamic.push((at, format!("a built URL `{s}`"))),
            Some(V::Str(..)) => {}
            _ => {}
        }
    }

    /// The next instruction's offset and a branch target, with the operand layouts of [`avm::check_stream`].
    fn step(&self, p: usize, op: u8) -> Result<(usize, Option<usize>), String> {
        let q = p + 1;
        let (n, t) = match op {
            0x00..=0x7F => (q, None),
            0x81 | 0x87 | 0x94 | 0x9F | 0x8B | 0x8C | 0xA1 | 0xA4..=0xA7 => (align4(q) + 4, None),
            avm::OP_BRANCH_ALWAYS | avm::OP_BRANCH_IF_TRUE | avm::OP_BRANCH_IF_FALSE => {
                let o = align4(q);
                let rel = self.r(o)? as u32 as i32;
                let end = o + 4;
                let t = usize::try_from(end as i64 + i64::from(rel)).ok();
                (end, t)
            }
            0x83 | 0x8A | avm::OP_CONSTANT_POOL | 0x96 => (align4(q) + 8, None),
            0x8D | 0xA2 | 0xAE | 0xAF | 0xB0..=0xB3 | avm::OP_PUSH_BYTE | 0xB9 => (q + 1, None),
            0xA3 | 0xB6 => (q + 2, None),
            0xB4 | 0xB7 => (q + 4, None),
            0x9A => (q, None),
            avm::OP_DEFINE_FUNCTION | avm::OP_DEFINE_FUNCTION2 => {
                let o = align4(q);
                let (size_at, body) = if op == avm::OP_DEFINE_FUNCTION {
                    (o + 12, o + 24)
                } else {
                    (o + 16, o + 28)
                };
                (body + self.r(size_at)?, None)
            }
            _ => return Err(format!("unknown-op: {op:#04x} at {p:#x}")),
        };
        Ok((n.min(self.apt.len()), t))
    }
}

/// A movie's `.apt` and `.const` members.
pub struct Movie<'a> {
    pub apt: &'a [u8],
    pub cst: &'a [u8],
}

/// The members of a `SwfMovie` `.res`: `(apt index, const index)`.
pub fn members(m: &[BigfEntry]) -> Result<(usize, usize), String> {
    let find = |ext: &str| {
        m.iter()
            .position(|e| e.name.to_ascii_lowercase().ends_with(ext))
            .ok_or_else(|| format!("no {ext} member"))
    };
    Ok((find(".apt")?, find(".const")?))
}

/// Scan a little-endian movie: every stream checked as [`avm::check_stream`] does (the gate's aptcheck), every
/// command send found.
pub fn scan(m: &Movie<'_>, proxies: &BTreeSet<String>) -> Result<Scan, String> {
    let table = ConstTable::parse(m.cst)?;
    let streams = movie::action_streams(m.apt, table.movie_offset)?;
    let mut s = Scanner {
        apt: m.apt,
        cst: m.cst,
        table: &table,
        proxies,
        scan: Scan::default(),
    };
    for g in 0..table.entries.len() {
        if let Some(v) = table.string(m.cst, g) {
            let v = v.to_string();
            s.note_mention(&v);
        }
    }
    for st in &streams {
        avm::check_stream(m.apt, st.start, table.entries.len())
            .map_err(|e| format!("aptcheck: stream at {:#x}: {e}", st.start))?;
        s.stream(st.start, None, None)
            .map_err(|e| format!("stream at {:#x}: {e}", st.start))?;
    }
    s.scan.streams = streams.len();
    Ok(s.scan)
}

/// One edit the pass made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub at: usize,
    pub from: String,
    pub to: String,
    /// What was repointed: `const <g>`, `inline <off>`, `data <off>`, `pool <list>[slot]`.
    pub how: String,
}

/// What the pass did to a movie.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rewritten {
    pub edits: Vec<Edit>,
    pub new_constants: usize,
    /// Sends the pass could not retarget in the movie (a pool past EA_PushConstant's u8 index): `(at, name)`.
    pub deferred: Vec<(usize, String)>,
}

fn append_str(buf: &mut Vec<u8>, s: &str) -> usize {
    while !buf.len().is_multiple_of(4) {
        buf.push(0);
    }
    let at = buf.len();
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
    at
}

fn put32(buf: &mut [u8], at: usize, v: usize) -> Result<(), String> {
    let v = u32::try_from(v).map_err(|_| format!("{v:#x} past 4 GiB"))?;
    buf.get_mut(at..at + 4)
        .ok_or_else(|| format!("word {at:#x} past the member"))?
        .copy_from_slice(&v.to_le_bytes());
    Ok(())
}

/// The global constant holding exactly `text`, or a new one appended (the entry table copied to the end of `.const`
/// with one more entry; the header's count and table offset repointed).
fn constant_for(cst: &mut Vec<u8>, text: &str, added: &mut usize) -> Result<usize, String> {
    let t = ConstTable::parse(cst)?;
    if let Some(g) = (0..t.entries.len()).find(|&g| t.string(cst, g) == Some(text)) {
        return Ok(g);
    }
    let sp = append_str(cst, text);
    while !cst.len().is_multiple_of(4) {
        cst.push(0);
    }
    let table_at = cst.len();
    for &(ty, v) in &t.entries {
        cst.extend_from_slice(&ty.to_le_bytes());
        cst.extend_from_slice(&v.to_le_bytes());
    }
    cst.extend_from_slice(&1u32.to_le_bytes());
    cst.extend_from_slice(&u32::try_from(sp).map_err(|e| e.to_string())?.to_le_bytes());
    put32(cst, 24, t.entries.len() + 1)?;
    put32(cst, 28, table_at)?;
    *added += 1;
    Ok(t.entries.len())
}

/// Apply the route table to one little-endian movie (its `.apt` and `.const` replaced in `members`).
pub fn rewrite(members_: &mut [BigfEntry], table: &Table) -> Result<Rewritten, String> {
    let (ai, ci) = members(members_)?;
    let mut apt = members_[ai].data.clone();
    let mut cst = members_[ci].data.clone();
    let sc = scan(
        &Movie {
            apt: &apt,
            cst: &cst,
        },
        &table.proxies,
    )?;
    let consts = ConstTable::parse(&cst)?;
    let mut out = Rewritten::default();
    // 1. constants that are a literal "FSCommand:<old>": the constant's value repointed (the string is a URL only)
    for g in 0..consts.entries.len() {
        let Some(s) = consts.string(&cst, g).map(str::to_string) else {
            continue;
        };
        let Some(name) = s.strip_prefix(PREFIX) else {
            continue;
        };
        if let Some(new) = table.new_name(name) {
            let at = append_str(&mut cst, &format!("{PREFIX}{new}"));
            put32(&mut cst, consts.value_at(g), at)?;
            out.edits.push(Edit {
                at: consts.value_at(g),
                from: name.into(),
                to: new.into(),
                how: format!("const {g}"),
            });
        }
    }
    // 2. each site whose name is pushed inline or by a proxy; a pool-pushed name gets a new slot of its own (the
    //    pool's list copied to the end of .apt with the new slots, the ConstantPool operand repointed, the push's index
    //    retargeted), so every other use of the old slot is untouched
    let mut extra: BTreeMap<usize, Vec<usize>> = BTreeMap::new(); // list -> new slots' global constants
    let mut pool_sites: Vec<(usize, bool, usize, usize)> = Vec::new(); // (push at, wide, list, global)
    for site in &sc.sites {
        let Some(new) = table.new_name(&site.name) else {
            continue;
        };
        let text = match site.via {
            Via::Url => format!("{PREFIX}{new}"),
            Via::Proxy => new.to_string(),
        };
        let how = match site.src {
            Some(Src::Inline(o)) => {
                let at = append_str(&mut apt, &text);
                put32(&mut apt, o, at)?;
                format!("inline {o:#x}")
            }
            // a literal URL constant was already repointed in step 1
            Some(src @ (Src::Pool { .. } | Src::Data { .. })) if site.via == Via::Url => {
                format!("const {}", src.global().unwrap_or(0))
            }
            Some(Src::Data { entry, .. }) => {
                let g = constant_for(&mut cst, &text, &mut out.new_constants)?;
                put32(&mut apt, entry, g)?;
                format!("data {entry:#x}")
            }
            Some(Src::Pool {
                at,
                wide,
                list,
                slot,
                ..
            }) => {
                // the pool already holds the new name in a slot the push can address: retarget the index only
                let n = sc
                    .cpools
                    .get(&list)
                    .and_then(|o| o.first())
                    .and_then(|&o| rd32(&apt, o))
                    .unwrap_or(0) as usize;
                let limit = if wide { n } else { n.min(256) };
                let have = (0..limit).find(|&k| {
                    rd32(&apt, list + 4 * k)
                        .and_then(|g| {
                            ConstTable::parse(&cst)
                                .ok()?
                                .string(&cst, g as usize)
                                .map(|x| x == text)
                        })
                        .unwrap_or(false)
                });
                if let Some(k) = have {
                    if wide {
                        let v = u16::try_from(k).map_err(|e| e.to_string())?;
                        apt[at + 1..at + 3].copy_from_slice(&v.to_le_bytes());
                    } else {
                        apt[at + 1] = u8::try_from(k).map_err(|e| e.to_string())?;
                    }
                    format!("pool {list:#x}[{slot}] -> existing slot {k}")
                } else if !wide && n + extra.get(&list).map_or(0, Vec::len) >= 256 {
                    // EA_PushConstant cannot address a new slot: left for the host registry (the gate accepts it
                    // only where the route table says `defer`)
                    out.deferred.push((site.at, site.name.clone()));
                    continue;
                } else {
                    let g = constant_for(&mut cst, &text, &mut out.new_constants)?;
                    pool_sites.push((at, wide, list, g));
                    let e = extra.entry(list).or_default();
                    if !e.contains(&g) {
                        e.push(g);
                    }
                    format!("pool {list:#x}[{slot}] -> new slot")
                }
            }
            None => continue,
        };
        out.edits.push(Edit {
            at: site.at,
            from: site.name.clone(),
            to: new.to_string(),
            how,
        });
    }
    for (list, gs) in &extra {
        let ops = sc.cpools.get(list).map_or(&[][..], Vec::as_slice);
        let [o] = ops else {
            return Err(format!(
                "{}: the pool list at {list:#x} is set by {} ConstantPool instruction(s), not one",
                table.game,
                ops.len()
            ));
        };
        let n = rd32(&apt, *o).ok_or("pool count past .apt")? as usize;
        while !apt.len().is_multiple_of(4) {
            apt.push(0);
        }
        let new_list = apt.len();
        for k in 0..n {
            let w = rd32(&apt, list + 4 * k).ok_or("pool list past .apt")?;
            apt.extend_from_slice(&w.to_le_bytes());
        }
        for &g in gs {
            apt.extend_from_slice(&u32::try_from(g).map_err(|e| e.to_string())?.to_le_bytes());
        }
        put32(&mut apt, *o, n + gs.len())?;
        put32(&mut apt, *o + 4, new_list)?;
        for &(at, wide, l, g) in &pool_sites {
            if l != *list {
                continue;
            }
            let slot = n + gs.iter().position(|&x| x == g).unwrap_or(0);
            if wide {
                let v = u16::try_from(slot)
                    .map_err(|_| format!("{}: pool slot {slot} past u16", table.game))?;
                apt[at + 1..at + 3].copy_from_slice(&v.to_le_bytes());
            } else {
                apt[at + 1] = u8::try_from(slot).map_err(|_| {
                    format!(
                        "{}: pool slot {slot} at {at:#x} does not fit EA_PushConstant's u8 index",
                        table.game
                    )
                })?;
            }
        }
    }
    members_[ai].data = apt;
    members_[ci].data = cst;
    Ok(out)
}

/// One problem the gate found.
pub type Finding = String;

/// The gate on a rewritten movie: aptcheck clean (every stream), every command routed, no dropped or renamed-away
/// command left, every dynamic send accepted by the table, and every original constant unchanged (index and value,
/// except the repointed command URLs). `pristine` is the movie before the pass.
pub fn gate(
    movie_name: &str,
    after: &Movie<'_>,
    pristine: &Movie<'_>,
    table: &Table,
) -> Vec<Finding> {
    let mut f = Vec::new();
    let sc = match scan(after, &table.proxies) {
        Ok(s) => s,
        Err(e) => return vec![format!("{movie_name}: {e}")],
    };
    let mut names: BTreeSet<&str> = sc.sites.iter().map(|s| s.name.as_str()).collect();
    names.extend(sc.mentions.iter().map(String::as_str));
    for n in names {
        match table.routes.get(n).map(|r| &r.0) {
            None if n == DROP_TARGET => {}
            None => f.push(format!("{movie_name}: unrouted console call `{n}`")),
            Some(Route::Rename(_) | Route::Drop(_)) => {
                if sc.sites.iter().any(|s| s.name == n)
                    && !table
                        .deferred
                        .contains(&(movie_name.to_string(), n.to_string()))
                {
                    f.push(format!(
                        "{movie_name}: `{n}` is still sent after the pass (route {})",
                        table.routes[n].0.kind()
                    ));
                }
            }
            Some(_) => {}
        }
    }
    let want = table.dynamic.get(movie_name).copied().unwrap_or(0);
    if sc.dynamic.len() != want {
        f.push(format!(
            "{movie_name}: {} dynamic send(s) ({}), the table accepts {want}",
            sc.dynamic.len(),
            sc.dynamic
                .iter()
                .map(|(a, w)| format!("{a:#x} {w}"))
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }
    if let (Ok(a), Ok(p)) = (
        ConstTable::parse(after.cst),
        ConstTable::parse(pristine.cst),
    ) {
        if a.movie_offset != p.movie_offset || a.entries.len() < p.entries.len() {
            f.push(format!("{movie_name}: .const header changed"));
        }
        for g in 0..p.entries.len().min(a.entries.len()) {
            let (ps, as_) = (p.string(pristine.cst, g), a.string(after.cst, g));
            let changed = p.entries[g].0 != a.entries[g].0
                || (ps != as_
                    && !ps.is_some_and(|s| {
                        s.strip_prefix(PREFIX)
                            .and_then(|n| table.new_name(n))
                            .map(|n| format!("{PREFIX}{n}"))
                            == as_.map(str::to_string)
                    }));
            if changed {
                f.push(format!(
                    "{movie_name}: constant {g} changed ({ps:?} -> {as_:?})"
                ));
            }
        }
    }
    // the pristine movie's resolved strings: each must read the same after the pass, or its route's new name at an
    // edited site
    if let Ok(b) = scan(pristine, &table.proxies) {
        let renamed = |old: &str| -> Option<String> {
            if let Some(n) = old.strip_prefix(PREFIX) {
                return table.new_name(n).map(|x| format!("{PREFIX}{x}"));
            }
            table.new_name(old).map(str::to_string)
        };
        let edited: BTreeSet<usize> = b
            .sites
            .iter()
            .filter(|s| table.new_name(&s.name).is_some())
            .filter_map(|s| match s.src {
                Some(Src::Pool { at, .. }) => Some(at),
                Some(Src::Data { entry, .. }) => Some(entry),
                Some(Src::Inline(o)) => b.values.keys().copied().find(|&k| k < o && o < k + 8),
                None => None,
            })
            .collect();
        for (k, v) in &b.values {
            let a = sc.values.get(k);
            let ok = a == Some(v)
                || (a.cloned() == renamed(v) && (edited.contains(k) || v.starts_with(PREFIX)));
            if !ok {
                f.push(format!(
                    "{movie_name}: the value at .apt {k:#x} changed ({v:?} -> {a:?})"
                ));
                break;
            }
        }
        // only editable bytes (pool indices, ConstantPool operands, PushData entries, inline operands) may differ in
        // the original part of .apt
        if after.apt.len() < pristine.apt.len() {
            f.push(format!("{movie_name}: .apt shrank"));
        }
        let common = pristine.apt.len().min(after.apt.len());
        if let Some(k) =
            (0..common).find(|&k| after.apt[k] != pristine.apt[k] && !b.editable.contains(&k))
        {
            f.push(format!(
                "{movie_name}: .apt byte {k:#x} changed outside an operand the pass may edit"
            ));
        }
    }
    f
}

/// The normalised command list of a scan: `name -> (route kind, sends)`, after the pass's renames.
#[must_use]
pub fn normalised(sc: &Scan, table: &Table) -> BTreeMap<String, (String, usize)> {
    let mut m: BTreeMap<String, (String, usize)> = BTreeMap::new();
    for s in &sc.sites {
        let kind = match table.routes.get(&s.name) {
            Some((r, _)) => r.kind().to_string(),
            None if s.name == DROP_TARGET => "drop-target".to_string(),
            None => "UNROUTED".to_string(),
        };
        m.entry(s.name.clone()).or_insert((kind, 0)).1 += 1;
    }
    m
}

// ---------------------------------------------------------------------------
// LV2: Pattern-matched operand patch table (E3a / E3b)
// ---------------------------------------------------------------------------

/// Classification of an in-place, offset-preserving `LV2` operand patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperandPatchKind {
    /// `E3a`: u8 constant-pool index retarget inside a `platform == 'Xenon'` guard.
    E3aConstantIndex,
    /// `E3b`: `'== Ps3'` boolean flip (`12 12` -> `17 73`), 2 bytes in place.
    E3bPs3Flip,
}

/// One pattern-matched `LV2` operand patch specification (never hard-coded offsets).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandPatch {
    pub name: String,
    pub kind: OperandPatchKind,
    /// Unique byte pattern searched on the pristine `.apt` member.
    pub pattern: Vec<u8>,
    /// Byte offset inside `pattern` where `replacement` is written.
    pub offset: usize,
    /// Exact-length replacement bytes (must not grow or shrink `.apt`).
    pub replacement: Vec<u8>,
}

/// One applied `LV2` operand edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandEdit {
    pub name: String,
    pub kind: OperandPatchKind,
    pub at: usize,
    pub before: Vec<u8>,
    pub after: Vec<u8>,
}

/// Standard `E3b` `'== Ps3'` flip bytes (`12 12` -> `17 73`).
pub const E3B_BEFORE: [u8; 2] = [0x12, 0x12];
pub const E3B_AFTER: [u8; 2] = [0x17, 0x73];

/// Find `pattern` in `haystack`, requiring an exact unique match (`matches == 1`).
pub fn find_unique_pattern(haystack: &[u8], pattern: &[u8]) -> Result<usize, String> {
    if pattern.is_empty() || pattern.len() > haystack.len() {
        return Err("invalid operand-patch pattern length".into());
    }
    let mut found = Vec::new();
    for i in 0..=haystack.len() - pattern.len() {
        if &haystack[i..i + pattern.len()] == pattern {
            found.push(i);
        }
    }
    match found.as_slice() {
        [only] => Ok(*only),
        [] => Err("operand-patch pattern matched 0 sites on pristine movie".into()),
        many => Err(format!(
            "operand-patch pattern matched {} sites ({:?}); must match exactly once",
            many.len(),
            many
        )),
    }
}

/// Apply `LV2` operand patches in place on `apt`, preserving all offsets and verifying unique matches.
pub fn apply_operand_patches(
    apt: &mut [u8],
    patches: &[OperandPatch],
) -> Result<Vec<OperandEdit>, String> {
    // First locate every site uniquely on the pristine bytes before mutating anything.
    let mut resolved = Vec::with_capacity(patches.len());
    for p in patches {
        if p.offset + p.replacement.len() > p.pattern.len() {
            return Err(format!("{}: replacement past pattern end", p.name));
        }
        let base = find_unique_pattern(apt, &p.pattern).map_err(|e| format!("{}: {e}", p.name))?;
        resolved.push((base + p.offset, p));
    }
    let mut edits = Vec::with_capacity(resolved.len());
    for (at, p) in resolved {
        let len = p.replacement.len();
        let before = apt[at..at + len].to_vec();
        apt[at..at + len].copy_from_slice(&p.replacement);
        edits.push(OperandEdit {
            name: p.name.clone(),
            kind: p.kind,
            at,
            before,
            after: p.replacement.clone(),
        });
    }
    Ok(edits)
}

// ---------------------------------------------------------------------------
// LV3: Appended menu-array filters (E4)
// ---------------------------------------------------------------------------

/// One menu array filter (`E4`): removes dead Xbox Live / party / marketplace / tutorial /
/// unimplemented entries so gamepad & keyboard focus compacts cleanly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuArrayFilter {
    pub page: String,
    pub array_name: String,
    pub hidden_entries: Vec<String>,
}

/// Commands that `LV3` must NEVER hide (achievements blade & Quick Match).
pub const LV3_KEPT_COMMANDS: &[&str] = &["showAchivementBlade", "startQuickMatch"];

/// Default `LV3` filter table for BF1943 and BFBC1.
#[must_use]
pub fn default_lv3_filters(game: &str) -> Vec<MenuArrayFilter> {
    match game {
        "bf1943" => vec![MenuArrayFilter {
            page: "main_nav".into(),
            array_name: "startMenuItems".into(),
            hidden_entries: vec![
                "inviteParty".into(),
                "joinParty".into(),
                "showMarketPlace".into(),
                "showGamerCard".into(),
                "startTutorial".into(),
                "squad".into(),
                "leaderboard".into(),
            ],
        }],
        "bfbc1" => vec![MenuArrayFilter {
            page: "main_nav".into(),
            array_name: "mainMenuItems".into(),
            hidden_entries: vec![
                "inviteToCouch".into(),
                "leaveCouch".into(),
                "showGamerCard".into(),
                "addFriend".into(),
                "messages".into(),
                "leaderboard".into(),
                "dogtags".into(),
            ],
        }],
        _ => Vec::new(),
    }
}

/// Filter `entries` through `filter`, guaranteeing `LV3_KEPT_COMMANDS` are never stripped.
#[must_use]
pub fn filter_menu_entries(entries: &[&str], filter: &MenuArrayFilter) -> Vec<String> {
    entries
        .iter()
        .filter(|&&e| {
            LV3_KEPT_COMMANDS.contains(&e)
                || !filter
                    .hidden_entries
                    .iter()
                    .any(|h| h.eq_ignore_ascii_case(e))
        })
        .map(|&s| s.to_string())
        .collect()
}

/// Assemble an `LV3` appended frame-action filter stream using `DefineFunction2` (`0x8E`),
/// `PushData` (`0x96`), and `SetRegister` (`0x87`), verifiable by `avm::check_stream`.
#[must_use]
pub fn build_lv3_filter_stream(const_indices: &[u32]) -> Vec<avm::Ins> {
    use avm::Ins;
    let body = vec![
        Ins::PushData(const_indices.to_vec()),
        Ins::SetRegister(1),
        Ins::Op(0x17), // Pop
    ];
    vec![
        Ins::ConstantPool,
        Ins::Function2 {
            reg_count: 2,
            flags: 0x0001,
            body,
        },
        Ins::SetRegister(0),
        Ins::Op(0x17), // Pop
        Ins::Op(avm::OP_END),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avm::{Ins, assemble};

    /// A one-frame movie whose frame action is `stream`, with `consts` as its constant strings.
    fn movie(stream: &[Ins], consts: &[&str], pool: &[u32]) -> Vec<BigfEntry> {
        // .apt: movie header at 0x10 (16 words), frames at 0x50 (1 frame), items at 0x58, action item at 0x5C,
        // code at 0x64
        let mut apt = vec![0u8; 0x64];
        let w =
            |b: &mut Vec<u8>, at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        w(&mut apt, 0x10, 9);
        w(&mut apt, 0x14, movie::APT_SIGNATURE);
        w(&mut apt, 0x18, 1);
        w(&mut apt, 0x1C, 0x50);
        w(&mut apt, 0x50, 1);
        w(&mut apt, 0x54, 0x58);
        w(&mut apt, 0x58, 0x5C);
        w(&mut apt, 0x5C, 1);
        w(&mut apt, 0x60, 0x64);
        let asm = assemble(stream, 0x64, pool).unwrap();
        apt.extend_from_slice(&asm.bytes);
        let mut cst = movie::CONST_MAGIC.to_vec();
        cst.extend_from_slice(&0x10u32.to_le_bytes());
        cst.extend_from_slice(&(consts.len() as u32).to_le_bytes());
        cst.extend_from_slice(&32u32.to_le_bytes());
        let strings_at = 32 + 8 * consts.len();
        let mut strings = Vec::new();
        for s in consts {
            cst.extend_from_slice(&1u32.to_le_bytes());
            cst.extend_from_slice(&((strings_at + strings.len()) as u32).to_le_bytes());
            strings.extend_from_slice(s.as_bytes());
            strings.push(0);
        }
        cst.extend_from_slice(&strings);
        vec![
            BigfEntry {
                name: "m.apt".into(),
                data: apt,
            },
            BigfEntry {
                name: "m.const".into(),
                data: cst,
            },
        ]
    }

    fn table() -> Table {
        Table::parse(
            "game test\nproxy fscommandProxy\nshowGamerCard drop live\nstartMusic rename startBackgroundMovie\nloadTexture pass\nconsoleTrace pass\nstartBackgroundMovie pass\n",
        )
        .unwrap()
    }

    fn mv(m: &[BigfEntry]) -> Movie<'_> {
        Movie {
            apt: &m[0].data,
            cst: &m[1].data,
        }
    }

    #[test]
    fn literal_urls_are_found_and_repointed() {
        // pool: 0 "FSCommand:showGamerCard", 1 "", 2 "FSCommand:loadTexture"
        let s = [
            Ins::ConstantPool,
            Ins::Pool(0xA2, 0),
            Ins::Pool(0xA2, 1),
            Ins::Op(0x9A),
            Ins::Pool(0xA2, 2),
            Ins::Str(0xA1, "x".into()),
            Ins::Op(0x9A),
            Ins::Op(avm::OP_END),
        ];
        let mut m = movie(
            &s,
            &["FSCommand:showGamerCard", "", "FSCommand:loadTexture"],
            &[0, 1, 2],
        );
        let t = table();
        let sc = scan(&mv(&m), &t.proxies).unwrap();
        let names: Vec<_> = sc.sites.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["showGamerCard", "loadTexture"]);
        let pristine = m.clone();
        let r = rewrite(&mut m, &t).unwrap();
        assert_eq!(r.edits.len(), 2, "{:?}", r.edits); // the constant, and the site noted
        let after = scan(&mv(&m), &t.proxies).unwrap();
        let names: Vec<_> = after.sites.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["consoleTrace", "loadTexture"]);
        assert_eq!(gate("m", &mv(&m), &mv(&pristine), &t), Vec::<String>::new());
    }

    #[test]
    fn proxy_calls_are_resolved_and_retargeted_per_site() {
        // _root.fscommandProxy("startMusic", "") ; _root.fscommandProxy("startMusic", "") via PushData
        // pool: 0 "", 1 "startMusic", 2 "_root", 3 "fscommandProxy"
        let s = [
            Ins::ConstantPool,
            Ins::Pool(0xA2, 0),
            Ins::Pool(0xA2, 1),
            Ins::PushByte(2),
            Ins::Pool(0xA2, 2),
            Ins::Op(0x1C),
            Ins::Pool(0xB2, 3),
            Ins::Op(avm::OP_END),
        ];
        let mut m = movie(
            &s,
            &["", "startMusic", "_root", "fscommandProxy"],
            &[0, 1, 2, 3],
        );
        let t = table();
        let sc = scan(&mv(&m), &t.proxies).unwrap();
        assert_eq!(sc.sites.len(), 1);
        assert_eq!(sc.sites[0].name, "startMusic");
        assert_eq!(sc.sites[0].via, Via::Proxy);
        let pristine = m.clone();
        let r = rewrite(&mut m, &t).unwrap();
        assert_eq!(r.new_constants, 1);
        let after = scan(&mv(&m), &t.proxies).unwrap();
        assert_eq!(after.sites[0].name, "startBackgroundMovie");
        // every original constant is still there with its value
        let c = ConstTable::parse(&m[1].data).unwrap();
        assert_eq!(c.string(&m[1].data, 1), Some("startMusic"));
        assert_eq!(gate("m", &mv(&m), &mv(&pristine), &t), Vec::<String>::new());
    }

    #[test]
    fn a_shared_pool_slot_gets_a_new_slot_and_its_other_use_is_kept() {
        // "startMusic" is also pushed as a plain value elsewhere in the same pool
        let s = [
            Ins::ConstantPool,
            Ins::Pool(0xA2, 0),
            Ins::Pool(0xA2, 1),
            Ins::PushByte(2),
            Ins::Pool(0xB0, 3),
            Ins::Pool(0xA2, 1),
            Ins::Op(0x17),
            Ins::Op(avm::OP_END),
        ];
        let mut m = movie(
            &s,
            &["", "startMusic", "_root", "fscommandProxy"],
            &[0, 1, 2, 3],
        );
        let pristine = m.clone();
        let t = table();
        rewrite(&mut m, &t).unwrap();
        let after = scan(&mv(&m), &t.proxies).unwrap();
        assert_eq!(after.sites[0].name, "startBackgroundMovie");
        // the plain push still reads "startMusic"
        let plain = after
            .values
            .iter()
            .filter(|(_, v)| v.as_str() == "startMusic")
            .count();
        assert_eq!(plain, 1, "{:?}", after.values);
        assert_eq!(gate("m", &mv(&m), &mv(&pristine), &t), Vec::<String>::new());
    }

    #[test]
    fn the_gate_refuses_a_changed_value() {
        let s = [
            Ins::ConstantPool,
            Ins::Pool(0xA2, 1),
            Ins::Op(0x17),
            Ins::Op(avm::OP_END),
        ];
        let m = movie(&s, &["a", "b"], &[0, 1]);
        let mut bad = m.clone();
        // retarget the push to slot 0 by hand: not an edit the routes allow
        let at = 0x64 + 12; // ConstantPool (12 bytes) at the code base, then the push
        assert_eq!(bad[0].data[at], 0xA2);
        bad[0].data[at + 1] = 0;
        let f = gate("m", &mv(&bad), &mv(&m), &table());
        assert!(f.iter().any(|x| x.contains("changed")), "{f:?}");
    }

    #[test]
    fn the_gate_refuses_unrouted_and_dynamic_sends() {
        let s = [
            Ins::ConstantPool,
            Ins::Pool(0xA2, 0),
            Ins::Pool(0xA2, 1),
            Ins::Op(0x9A),
            Ins::Pool(0xA2, 2),
            Ins::Pool(0xA2, 3),
            Ins::Op(0x47),
            Ins::Pool(0xA2, 1),
            Ins::Op(0x9A),
            Ins::Op(avm::OP_END),
        ];
        let m = movie(
            &s,
            &["FSCommand:joinParty", "", "FSCommand:", "x"],
            &[0, 1, 2, 3],
        );
        let t = table();
        let f = gate("m", &mv(&m), &mv(&m), &t);
        assert!(
            f.iter()
                .any(|x| x.contains("unrouted console call `joinParty`")),
            "{f:?}"
        );
        assert!(f.iter().any(|x| x.contains("1 dynamic send")), "{f:?}");
    }

    #[test]
    fn route_files_parse() {
        let t = Table::parse("game g\nproxy p\ndynamic main_root 1 # the proxy\na pass\nb host XBM2 # x\nc keep ownership\n").unwrap();
        assert_eq!(t.routes["b"].0, Route::Host("XBM2".into()));
        assert_eq!(t.routes["b"].1, "x");
        assert_eq!(t.dynamic["main_root"], 1);
        assert!(Table::parse("a pass\n").is_err());
        assert!(Table::parse("game g\na pass\na drop x\n").is_err());
        assert!(Table::parse("game g\na frob\n").is_err());
    }

    #[test]
    fn lv2_operand_patches_match_uniquely_and_preserve_offsets() {
        // Stream with E3a pool index (0xA2 0x01) and E3b '== Ps3' guard (0x12 0x12)
        let s = [
            Ins::ConstantPool,
            Ins::Pool(0xA2, 0),
            Ins::Pool(0xA2, 1),
            Ins::Op(0x12),
            Ins::Op(0x12),
            Ins::Op(avm::OP_END),
        ];
        let mut m = movie(&s, &["platform", "Xenon", "Win32"], &[0, 1, 2]);
        let orig_len = m[0].data.len();

        let patches = vec![
            OperandPatch {
                name: "e3a_xenon_guard".into(),
                kind: OperandPatchKind::E3aConstantIndex,
                pattern: vec![0xA2, 0x00, 0xA2, 0x01, 0x12, 0x12],
                offset: 3,
                replacement: vec![0x02],
            },
            OperandPatch {
                name: "e3b_ps3_flip".into(),
                kind: OperandPatchKind::E3bPs3Flip,
                pattern: vec![0xA2, 0x00, 0xA2, 0x01, 0x12, 0x12],
                offset: 4,
                replacement: E3B_AFTER.to_vec(),
            },
        ];
        let edits = apply_operand_patches(&mut m[0].data, &patches).unwrap();
        assert_eq!(edits.len(), 2);
        assert_eq!(m[0].data.len(), orig_len, "LV2 must not shift offsets");
        assert_eq!(edits[0].before, vec![0x01]);
        assert_eq!(edits[0].after, vec![0x02]);
        assert_eq!(edits[1].before, E3B_BEFORE);
        assert_eq!(edits[1].after, E3B_AFTER);
        // Rewritten stream still passes aptcheck cleanly
        avm::check_stream(&m[0].data, 0x64, 3).unwrap();

        // Duplicate pattern must be rejected
        let dup = vec![0x12, 0x12, 0x12, 0x12];
        assert!(find_unique_pattern(&dup, &[0x12, 0x12]).is_err());
    }

    #[test]
    fn lv3_appended_filters_keep_achievements_and_quickmatch_and_pass_aptcheck() {
        let f43 = default_lv3_filters("bf1943");
        assert_eq!(f43.len(), 1);
        let kept43 = filter_menu_entries(
            &[
                "startQuickMatch",
                "inviteParty",
                "showMarketPlace",
                "startTutorial",
                "leaderboard",
                "showAchivementBlade",
                "settings",
            ],
            &f43[0],
        );
        assert_eq!(
            kept43,
            vec!["startQuickMatch", "showAchivementBlade", "settings"]
        );

        let fbc1 = default_lv3_filters("bfbc1");
        assert_eq!(fbc1.len(), 1);
        let keptbc1 = filter_menu_entries(
            &[
                "startQuickMatch",
                "sp",
                "mp",
                "leaderboard",
                "dogtags",
                "showGamerCard",
                "showAchivementBlade",
            ],
            &fbc1[0],
        );
        assert_eq!(
            keptbc1,
            vec!["startQuickMatch", "sp", "mp", "showAchivementBlade"]
        );

        // Assemble LV3 DefineFunction2 + PushData + SetRegister stream and verify with check_stream
        let stream = build_lv3_filter_stream(&[0, 1, 2]);
        let asm = assemble(&stream, 0x64, &[0, 1, 2]).unwrap();
        let mut apt = vec![0u8; 0x64];
        apt.extend_from_slice(&asm.bytes);
        let stats = avm::check_stream(&apt, 0x64, 3).unwrap();
        assert_eq!(stats.functions, 1);
        assert!(stats.instructions >= 6);
    }
}
