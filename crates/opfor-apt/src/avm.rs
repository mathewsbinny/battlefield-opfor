//! A small assembler and checker for EA APT byte code (AVM1 plus EA's opcodes), little-endian (PC).
//!
//! The assembler lays out a top-level action stream with its `DefineFunction` bodies, inline C strings
//! and one `ConstantPool` list, computing operand alignment, function body sizes and branch offsets
//! from labels, so no offset is written by hand. The checker decodes a written stream with the suite's
//! operand layouts (spec `formats/apt.md`, APT-CODE-1 - APT-CODE-7) and refuses what the suite's
//! `aptcheck check` reports: an End (0x00) inside a function body, a body that does not decode exactly
//! to its stated size, a branch that does not land on an instruction of its own stream (or the end of
//! the body that holds it), an unknown operand opcode, a pool index past the current pool.

use std::collections::{BTreeMap, HashSet};

/// The `DefineFunction` magic words that follow the body size (APT-CODE-4).
const FUNC_MAGIC: [u32; 2] = [0x9876_5432, 0x1234_5678];

pub const OP_END: u8 = 0x00;
pub const OP_SET_REGISTER: u8 = 0x87;
pub const OP_CONSTANT_POOL: u8 = 0x88;
pub const OP_DEFINE_FUNCTION: u8 = 0x9B;
pub const OP_DEFINE_FUNCTION2: u8 = 0x8E;
pub const OP_PUSH_DATA: u8 = 0x96;
pub const OP_BRANCH_ALWAYS: u8 = 0x99;
pub const OP_BRANCH_IF_TRUE: u8 = 0x9D;
pub const OP_BRANCH_IF_FALSE: u8 = 0xB8;
pub const OP_PUSH_BYTE: u8 = 0xB5;

/// One instruction (or a label) of a stream to assemble.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ins {
    /// An opcode without an operand: below 0x80, or `GetURL2` (0x9A).
    Op(u8),
    /// A pool form (0xA2, 0xAE, 0xAF, 0xB0 - 0xB3) with its u8 constant-pool index.
    Pool(u8, u8),
    /// `EA_PushByte` (0xB5) with its i8 operand.
    PushByte(i8),
    /// `SetRegister` (0x87) with its aligned u32 register index (`LV3`).
    SetRegister(u32),
    /// `PushData` (0x96): aligned count + pointer to a list of u32 global constant indices (`LV3`).
    PushData(Vec<u32>),
    /// A branch (0x99, 0x9D, 0xB8) to a label of the same stream.
    Branch(u8, usize),
    /// A string operand form (0xA1, 0xA4 - 0xA7, 0x8B, 0x8C): an aligned pointer to an inline C string.
    Str(u8, String),
    /// `ConstantPool` (0x88): an aligned count and pointer to the assembler's pool list.
    ConstantPool,
    /// `DefineFunction` (0x9B) of an anonymous function without parameters.
    Function(Vec<Ins>),
    /// `DefineFunction2` (0x8E) of an anonymous function with register count & flags (`LV3`).
    Function2 {
        reg_count: u16,
        flags: u16,
        body: Vec<Ins>,
    },
    /// A branch target: the offset of the next instruction (or the end of the enclosing body).
    Label(usize),
}

fn align4(v: usize) -> usize {
    (v + 3) & !3
}

/// Where the operand of an aligned form starts, the instruction at `at`.
fn aligned_operand(at: usize) -> usize {
    align4(at + 1)
}

#[derive(Default)]
struct Layout {
    labels: BTreeMap<usize, usize>,
    strings: Vec<String>,
    push_data_lists: Vec<Vec<u32>>,
}

impl Layout {
    fn string(&mut self, s: &str) {
        if !self.strings.iter().any(|x| x == s) {
            self.strings.push(s.to_string());
        }
    }

    /// Lay out `stream` from absolute offset `at`; returns the offset after it.
    fn pass(&mut self, stream: &[Ins], mut at: usize) -> Result<usize, String> {
        for ins in stream {
            at = match ins {
                Ins::Op(op) => {
                    if *op >= 0x80 && *op != 0x9A {
                        return Err(format!("opcode {op:#04x} needs an operand"));
                    }
                    at + 1
                }
                Ins::Pool(op, _) => {
                    if !matches!(op, 0xA2 | 0xAE | 0xAF | 0xB0..=0xB3) {
                        return Err(format!("opcode {op:#04x} is not a pool form"));
                    }
                    at + 2
                }
                Ins::PushByte(_) => at + 2,
                Ins::SetRegister(_) => aligned_operand(at) + 4,
                Ins::PushData(items) => {
                    self.push_data_lists.push(items.clone());
                    aligned_operand(at) + 8
                }
                Ins::Branch(op, _) => {
                    if !matches!(
                        *op,
                        OP_BRANCH_ALWAYS | OP_BRANCH_IF_TRUE | OP_BRANCH_IF_FALSE
                    ) {
                        return Err(format!("opcode {op:#04x} is not a branch"));
                    }
                    aligned_operand(at) + 4
                }
                Ins::Str(op, s) => {
                    if !matches!(op, 0xA1 | 0xA4..=0xA7 | 0x8B | 0x8C) {
                        return Err(format!("opcode {op:#04x} has no string operand"));
                    }
                    self.string(s);
                    aligned_operand(at) + 4
                }
                Ins::ConstantPool => aligned_operand(at) + 8,
                Ins::Function(body) => {
                    self.string("");
                    let start = aligned_operand(at) + 24;
                    self.pass(body, start)?
                }
                Ins::Function2 { body, .. } => {
                    self.string("");
                    let start = aligned_operand(at) + 28;
                    self.pass(body, start)?
                }
                Ins::Label(id) => {
                    if self.labels.insert(*id, at).is_some() {
                        return Err(format!("label {id} defined twice"));
                    }
                    at
                }
            };
        }
        Ok(at)
    }
}

struct Emitter<'a> {
    out: Vec<u8>,
    base: usize,
    labels: &'a BTreeMap<usize, usize>,
    strings: &'a BTreeMap<String, usize>,
    pool_list: usize,
    pool_len: usize,
    push_data_offsets: &'a [usize],
    push_data_cursor: usize,
}

impl Emitter<'_> {
    fn at(&self) -> usize {
        self.base + self.out.len()
    }

    fn pad_to(&mut self, abs: usize) {
        while self.at() < abs {
            self.out.push(0);
        }
    }

    fn word(&mut self, v: u32) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }

    fn ptr(v: usize) -> Result<u32, String> {
        u32::try_from(v).map_err(|_| format!("offset {v:#x} past 4 GiB"))
    }

    fn emit(&mut self, stream: &[Ins]) -> Result<(), String> {
        for ins in stream {
            let at = self.at();
            match ins {
                Ins::Op(op) => self.out.push(*op),
                Ins::Pool(op, idx) => {
                    if usize::from(*idx) >= self.pool_len {
                        return Err(format!(
                            "pool index {idx} past the {} pool constants",
                            self.pool_len
                        ));
                    }
                    self.out.extend_from_slice(&[*op, *idx]);
                }
                Ins::PushByte(v) => self
                    .out
                    .extend_from_slice(&[OP_PUSH_BYTE, v.to_le_bytes()[0]]),
                Ins::SetRegister(reg) => {
                    self.out.push(OP_SET_REGISTER);
                    self.pad_to(aligned_operand(at));
                    self.word(*reg);
                }
                Ins::PushData(items) => {
                    self.out.push(OP_PUSH_DATA);
                    self.pad_to(aligned_operand(at));
                    let list_off = self.push_data_offsets[self.push_data_cursor];
                    self.push_data_cursor += 1;
                    self.word(Self::ptr(items.len())?);
                    self.word(Self::ptr(list_off)?);
                }
                Ins::Branch(op, label) => {
                    let target = *self
                        .labels
                        .get(label)
                        .ok_or_else(|| format!("label {label} not defined"))?;
                    self.out.push(*op);
                    self.pad_to(aligned_operand(at));
                    let end = self.at() + 4;
                    let rel = i64::try_from(target).map_err(|e| e.to_string())?
                        - i64::try_from(end).map_err(|e| e.to_string())?;
                    let rel = i32::try_from(rel).map_err(|e| e.to_string())?;
                    self.out.extend_from_slice(&rel.to_le_bytes());
                }
                Ins::Str(op, s) => {
                    self.out.push(*op);
                    self.pad_to(aligned_operand(at));
                    let p = self.strings[s.as_str()];
                    self.word(Self::ptr(p)?);
                }
                Ins::ConstantPool => {
                    self.out.push(OP_CONSTANT_POOL);
                    self.pad_to(aligned_operand(at));
                    self.word(Self::ptr(self.pool_len)?);
                    self.word(Self::ptr(self.pool_list)?);
                }
                Ins::Function(body) => {
                    self.out.push(OP_DEFINE_FUNCTION);
                    self.pad_to(aligned_operand(at));
                    let size_at = self.out.len() + 12;
                    self.word(Self::ptr(self.strings[""])?); // P name: the empty string
                    self.word(0); // parameter count
                    self.word(0); // P parameters
                    self.word(0); // body size, filled in below
                    self.word(FUNC_MAGIC[0]);
                    self.word(FUNC_MAGIC[1]);
                    let start = self.at();
                    self.emit(body)?;
                    let size = Self::ptr(self.at() - start)?;
                    self.out[size_at..size_at + 4].copy_from_slice(&size.to_le_bytes());
                }
                Ins::Function2 {
                    reg_count,
                    flags,
                    body,
                } => {
                    self.out.push(OP_DEFINE_FUNCTION2);
                    self.pad_to(aligned_operand(at));
                    let size_at = self.out.len() + 16;
                    self.word(Self::ptr(self.strings[""])?); // P name
                    self.word(0); // parameter count
                    self.word(u32::from(*reg_count) | (u32::from(*flags) << 16));
                    self.word(0); // P parameters
                    self.word(0); // body size, filled in below
                    self.word(FUNC_MAGIC[0]);
                    self.word(FUNC_MAGIC[1]);
                    let start = self.at();
                    self.emit(body)?;
                    let size = Self::ptr(self.at() - start)?;
                    self.out[size_at..size_at + 4].copy_from_slice(&size.to_le_bytes());
                }
                Ins::Label(_) => {}
            }
        }
        Ok(())
    }
}

/// An assembled stream: its bytes and where its parts are, all as absolute offsets into `.apt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assembled {
    /// Code, inline strings, then the 4-aligned pool list (one u32 global constant index per entry).
    pub bytes: Vec<u8>,
    /// The absolute offset of the code (the action's P code).
    pub base: usize,
    /// The absolute offset where the code ends (the strings start).
    pub code_end: usize,
    /// The absolute offset of the pool list.
    pub pool_list: usize,
}

/// Assemble `stream` at absolute `.apt` offset `base` (a multiple of 4), with `pool` as the
/// `ConstantPool` list of global constant indices. The stream must end with `Ins::Op(OP_END)`.
pub fn assemble(stream: &[Ins], base: usize, pool: &[u32]) -> Result<Assembled, String> {
    if !base.is_multiple_of(4) {
        return Err(format!("code base {base:#x} is not 4-aligned"));
    }
    if stream.last() != Some(&Ins::Op(OP_END)) {
        return Err("a top-level stream must end with End".into());
    }
    let mut lay = Layout::default();
    let code_end = lay.pass(stream, base)?;
    let mut strings = BTreeMap::new();
    let mut cur = code_end;
    for s in &lay.strings {
        strings.insert(s.clone(), cur);
        cur += s.len() + 1;
    }
    let pool_list = align4(cur);
    let mut pd_cur = pool_list + pool.len() * 4;
    let mut push_data_offsets = Vec::with_capacity(lay.push_data_lists.len());
    for list in &lay.push_data_lists {
        push_data_offsets.push(pd_cur);
        pd_cur += list.len() * 4;
    }
    let mut em = Emitter {
        out: Vec::new(),
        base,
        labels: &lay.labels,
        strings: &strings,
        pool_list,
        pool_len: pool.len(),
        push_data_offsets: &push_data_offsets,
        push_data_cursor: 0,
    };
    em.emit(stream)?;
    if em.at() != code_end {
        return Err(format!(
            "layout ended at {code_end:#x}, emission at {:#x}",
            em.at()
        ));
    }
    for s in &lay.strings {
        em.out.extend_from_slice(s.as_bytes());
        em.out.push(0);
    }
    em.pad_to(pool_list);
    for &g in pool {
        em.word(g);
    }
    for list in &lay.push_data_lists {
        for &g in list {
            em.word(g);
        }
    }
    Ok(Assembled {
        bytes: em.out,
        base,
        code_end,
        pool_list,
    })
}

fn rd32(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at..at + 4)
        .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
        .ok_or_else(|| format!("operand at {at:#x} past the end"))
}

/// What `check_stream` found in a stream that passed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamStats {
    pub instructions: usize,
    pub functions: usize,
}

struct Checker<'a> {
    apt: &'a [u8],
    nconst: usize,
    stats: StreamStats,
}

impl Checker<'_> {
    /// Decode one stream: the top level (`limit` None, ends at End) or a function body
    /// (`[start, limit)`); `pool` is the current pool size inherited at its definition.
    fn stream(
        &mut self,
        start: usize,
        limit: Option<usize>,
        mut pool: usize,
    ) -> Result<(), String> {
        let a = self.apt;
        let mut starts = HashSet::new();
        let mut branches: Vec<(usize, usize)> = Vec::new();
        let mut p = start;
        loop {
            if let Some(end) = limit {
                if p == end {
                    break;
                }
                if p > end {
                    return Err(format!(
                        "body-end: the body at {start:#x} decodes past its end {end:#x}"
                    ));
                }
            }
            let op = *a
                .get(p)
                .ok_or_else(|| format!("stream at {start:#x} runs past the end of .apt"))?;
            starts.insert(p);
            self.stats.instructions += 1;
            let q = p + 1;
            let next = match op {
                OP_END => {
                    if limit.is_some() {
                        return Err(format!(
                            "end-in-function: End at {p:#x} inside the function body at {start:#x}"
                        ));
                    }
                    break;
                }
                0x01..=0x7F => q,
                0x81 | 0x87 | 0x94 | 0x9F => aligned_operand(p) + 4,
                OP_BRANCH_ALWAYS | OP_BRANCH_IF_TRUE | OP_BRANCH_IF_FALSE => {
                    let o = aligned_operand(p);
                    let rel = rd32(a, o)? as i32;
                    let end = o + 4;
                    let target = end as i64 + i64::from(rel);
                    let target = usize::try_from(target)
                        .map_err(|_| format!("branch-target: {p:#x} branches before .apt"))?;
                    branches.push((p, target));
                    end
                }
                0x83 | 0x8A => aligned_operand(p) + 8,
                OP_CONSTANT_POOL | 0x96 => {
                    let o = aligned_operand(p);
                    let n = rd32(a, o)? as usize;
                    let list = rd32(a, o + 4)? as usize;
                    for k in 0..n {
                        let g = rd32(a, list + k * 4)? as usize;
                        if g >= self.nconst {
                            return Err(format!(
                                "const-index: {p:#x} lists constant {g} past the {} constants",
                                self.nconst
                            ));
                        }
                    }
                    if op == OP_CONSTANT_POOL {
                        pool = n;
                    }
                    o + 8
                }
                0x8B | 0x8C | 0xA1 | 0xA4..=0xA7 => {
                    let o = aligned_operand(p);
                    let s = rd32(a, o)? as usize;
                    if s >= a.len() {
                        return Err(format!("string operand of {p:#x} points past .apt"));
                    }
                    o + 4
                }
                0x8D => q + 1,
                0xA2 | 0xAE | 0xAF | 0xB0..=0xB3 => {
                    let ix = *a.get(q).ok_or("pool operand past the end")? as usize;
                    if ix >= pool {
                        return Err(format!(
                            "const-index: {p:#x} pool index {ix} past the current pool ({pool})"
                        ));
                    }
                    q + 1
                }
                0xA3 | 0xB6 => q + 2,
                0xB4 | 0xB7 => q + 4,
                OP_PUSH_BYTE | 0xB9 => q + 1,
                0x9A => q,
                OP_DEFINE_FUNCTION | OP_DEFINE_FUNCTION2 => {
                    let o = aligned_operand(p);
                    let (size_at, body) = if op == OP_DEFINE_FUNCTION {
                        (o + 12, o + 24)
                    } else {
                        (o + 16, o + 28)
                    };
                    let size = rd32(a, size_at)? as usize;
                    self.stats.functions += 1;
                    self.stream(body, Some(body + size), pool)?;
                    body + size
                }
                _ => return Err(format!("unknown-op: {op:#04x} at {p:#x}")),
            };
            p = next;
        }
        for (at, target) in branches {
            if !(starts.contains(&target) || limit == Some(target)) {
                return Err(format!(
                    "branch-target: {at:#x} lands on {target:#x}, not an instruction of its stream"
                ));
            }
        }
        Ok(())
    }
}

/// Decode the top-level stream at `start` of a little-endian `.apt` member with `nconst` constants
/// and check it (and every function body in it) against APT-CODE-1 - APT-CODE-7.
pub fn check_stream(apt: &[u8], start: usize, nconst: usize) -> Result<StreamStats, String> {
    let mut c = Checker {
        apt,
        nconst,
        stats: StreamStats::default(),
    };
    c.stream(start, None, 0)?;
    Ok(c.stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checked(stream: &[Ins], base: usize, pool: &[u32]) -> Assembled {
        let asm = assemble(stream, base, pool).unwrap();
        let mut apt = vec![0u8; base];
        apt.extend_from_slice(&asm.bytes);
        check_stream(&apt, base, 1000).unwrap();
        asm
    }

    #[test]
    fn aligns_operands_and_resolves_branches() {
        let s = [
            Ins::ConstantPool,
            Ins::Pool(0xA2, 0),
            Ins::Op(0x1C),
            Ins::Branch(OP_BRANCH_IF_TRUE, 1),
            Ins::Op(0x17),
            Ins::Label(1),
            Ins::Op(OP_END),
        ];
        let asm = checked(&s, 0x100, &[7]);
        // 88 pad pad pad | count | list ; a2 00 1c | 9d | rel (aligned at 0x110) ; 17 ; 00
        assert_eq!(
            &asm.bytes[..12],
            &[0x88, 0, 0, 0, 1, 0, 0, 0, 0x18, 0x01, 0, 0]
        );
        assert_eq!(&asm.bytes[12..16], &[0xA2, 0x00, 0x1C, 0x9D]);
        assert_eq!(i32::from_le_bytes(asm.bytes[16..20].try_into().unwrap()), 1);
        assert_eq!(asm.bytes[20], 0x17);
        assert_eq!(asm.bytes[21], OP_END);
        assert_eq!(asm.pool_list, 0x118);
        assert_eq!(&asm.bytes[0x18..0x1C], &7u32.to_le_bytes());
    }

    #[test]
    fn function_body_ends_on_its_size_without_end() {
        let s = [
            Ins::ConstantPool,
            Ins::Function(vec![
                Ins::Pool(0xA2, 0),
                Ins::Branch(OP_BRANCH_ALWAYS, 9),
                Ins::Op(0x17),
                Ins::Label(9),
            ]),
            Ins::Op(0x17),
            Ins::Op(OP_END),
        ];
        let asm = checked(&s, 0, &[1]);
        // ConstantPool 0..12; DefineFunction at 12, operand at 16, size word at 28, body at 40
        let body = 40;
        let size = u32::from_le_bytes(asm.bytes[28..32].try_into().unwrap()) as usize;
        // a2 00 | 99 pad | rel | 17 ; the branch lands on the body's end
        assert_eq!(size, 2 + 2 + 4 + 1);
        assert_eq!(asm.bytes[body + size - 1], 0x17);
        assert_eq!(asm.bytes[body + size], 0x17);
        assert_eq!(asm.bytes[body + size + 1], OP_END);
        assert_eq!(i32::from_le_bytes(asm.bytes[44..48].try_into().unwrap()), 1);
    }

    #[test]
    fn checker_refuses_end_in_function() {
        let s = [Ins::Function(vec![Ins::Op(0x17)]), Ins::Op(OP_END)];
        let mut asm = assemble(&s, 0, &[]).unwrap();
        // DefineFunction at 0: size word at 16, body at 28; grow the body by an End
        asm.bytes[16] = 2;
        asm.bytes.insert(29, OP_END);
        let e = check_stream(&asm.bytes, 0, 10).unwrap_err();
        assert!(e.starts_with("end-in-function"), "{e}");
    }

    #[test]
    fn checker_refuses_misaligned_body_end_and_bad_targets() {
        // a body whose size cuts an instruction in two
        let s = [
            Ins::ConstantPool,
            Ins::Function(vec![Ins::Pool(0xA2, 0)]),
            Ins::Op(OP_END),
        ];
        let mut asm = assemble(&s, 0, &[1]).unwrap();
        asm.bytes[28] = 1;
        let e = check_stream(&asm.bytes, 0, 10).unwrap_err();
        assert!(e.starts_with("body-end") || e.contains("past"), "{e}");
        // a branch into the middle of an instruction
        let s = [
            Ins::ConstantPool,
            Ins::Branch(OP_BRANCH_ALWAYS, 1),
            Ins::Label(1),
            Ins::Pool(0xA2, 0),
            Ins::Op(OP_END),
        ];
        let mut asm = assemble(&s, 0, &[1]).unwrap();
        let rel = i32::from_le_bytes(asm.bytes[16..20].try_into().unwrap());
        asm.bytes[16..20].copy_from_slice(&(rel + 1).to_le_bytes());
        let e = check_stream(&asm.bytes, 0, 10).unwrap_err();
        assert!(e.starts_with("branch-target"), "{e}");
    }

    #[test]
    fn checker_refuses_pool_index_past_pool() {
        let s = [Ins::ConstantPool, Ins::Pool(0xA2, 0), Ins::Op(OP_END)];
        let mut asm = assemble(&s, 0, &[1]).unwrap();
        asm.bytes[13] = 5;
        let e = check_stream(&asm.bytes, 0, 10).unwrap_err();
        assert!(e.starts_with("const-index"), "{e}");
    }
}
