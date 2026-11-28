//! NaN-safe count-down loops in DICE's APT byte code.
//!
//! DICE's `dice.EventManager` (BFBC1 `main_root`: `addListener`, `broadcastMsg`, `removeListener`,
//! `removeManager` ...) walks its arrays with `for (i = a.length; --i >= 0;)`, compiled as
//!
//! ```text
//! Decrement; SetRegister n; EA_PushZero; Less2; Not; Not; BranchIfTrue <exit>
//! 51         87 .. <n>      59           48     12   12   9D ..
//! ```
//!
//! `Less2(i, 0)` is `undefined` when `i` is NaN (a `this` whose `_listeners` is not an array:
//! `undefined.length - 1`), `Not Not undefined` is false, and the loop never exits: the BFBC1 menu
//! hang of 2026-11-27 (`removeListener` at `.apt` 0x131F8).
//!
//! The guard rewrites the four one-byte opcodes after `EA_PushZero` and the branch's opcode, in
//! place (every instruction keeps its offset and size; the branch operand is unchanged):
//!
//! ```text
//! EA_PushZero; Less2; EA_PushFalse; StrictEquals; EA_BranchIfFalse <exit>
//! 59           48     74            66            B8 ..
//! ```
//!
//! The loop goes on only while `(i < 0) === false`, so it exits for `i < 0` (as before) and for a
//! NaN or undefined count. For every number the two forms take the same branch.

use crate::bigf;

const DECREMENT: u8 = 0x51;
const SET_REGISTER: u8 = 0x87;
const OLD: [u8; 5] = [0x59, 0x48, 0x12, 0x12, 0x9D];
const NEW: [u8; 5] = [0x59, 0x48, 0x74, 0x66, 0xB8];

/// Offsets (in `.apt`) of the guarded `EA_PushZero` instructions.
#[must_use]
pub fn find(apt: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    for p in 0..apt.len().saturating_sub(16) {
        if apt[p] != DECREMENT || apt[p + 1] != SET_REGISTER {
            continue;
        }
        // SetRegister's i32 operand is 4-aligned; padding bytes are zero
        let op = (p + 2 + 3) & !3;
        if apt[p + 2..op].iter().any(|&b| b != 0) {
            continue;
        }
        let after = op + 4;
        if apt.get(after..after + 5) == Some(OLD.as_slice()) {
            out.push(after);
        }
    }
    out
}

/// Whether a guard is already in place at `at` (an `EA_PushZero` offset).
#[must_use]
pub fn is_guarded(apt: &[u8], at: usize) -> bool {
    apt.get(at..at + 5) == Some(NEW.as_slice())
}

/// Guard every count-down loop of a little-endian `SwfMovie` `.res`. Returns the movie and the
/// `.apt` offsets guarded (empty: nothing to do, the bytes come back unchanged).
pub fn patch(res: &[u8]) -> Result<(Vec<u8>, Vec<usize>), String> {
    let mut members = bigf::parse(res)?;
    let i = members
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".apt"))
        .ok_or("no .apt")?;
    let sites = find(&members[i].data);
    if sites.is_empty() {
        return Ok((res.to_vec(), sites));
    }
    for &at in &sites {
        members[i].data[at..at + 5].copy_from_slice(&NEW);
    }
    Ok((bigf::write(&members), sites))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avm::{self, Ins, OP_END};

    /// `while (--r2 >= 0) {}` as DICE compiles it, at an offset where SetRegister needs padding.
    fn loop_code() -> Vec<u8> {
        let mut c = vec![0x00u8; 0x20];
        let p = 0x11; // Decrement at 0x11, SetRegister at 0x12, operand at 0x14
        c[p] = 0x51;
        c[p + 1] = 0x87;
        c.extend_from_slice(&[0; 8]);
        c[0x14..0x18].copy_from_slice(&2u32.to_le_bytes());
        c.truncate(0x18);
        c.extend_from_slice(&OLD);
        c.extend_from_slice(&[0, 0, 0]); // BranchIfTrue at 0x1C: its operand is aligned at 0x20
        c.extend_from_slice(&8i32.to_le_bytes());
        c
    }

    #[test]
    fn finds_and_rewrites_the_loop_in_place() {
        let c = loop_code();
        assert_eq!(find(&c), vec![0x18]);
        let mut d = c.clone();
        let at = find(&d)[0];
        d[at..at + 5].copy_from_slice(&NEW);
        assert!(is_guarded(&d, at));
        assert_eq!(d.len(), c.len());
        // only the three opcodes changed
        let diff: Vec<usize> = (0..c.len()).filter(|&k| c[k] != d[k]).collect();
        assert_eq!(diff, vec![0x1A, 0x1B, 0x1C]);
        assert!(find(&d).is_empty(), "a guarded loop is not found again");
    }

    #[test]
    fn the_guarded_form_decodes_like_the_original() {
        // the same instruction boundaries: the checker accepts both and counts the same instructions
        let body = |guarded: bool| {
            let mut s = vec![
                Ins::Label(1),
                Ins::Op(0x51),
                Ins::Op(0x4C),
                Ins::Op(0x59),
                Ins::Op(0x48),
            ];
            if guarded {
                s.extend([
                    Ins::Op(0x74),
                    Ins::Op(0x66),
                    Ins::Branch(avm::OP_BRANCH_IF_FALSE, 2),
                ]);
            } else {
                s.extend([
                    Ins::Op(0x12),
                    Ins::Op(0x12),
                    Ins::Branch(avm::OP_BRANCH_IF_TRUE, 2),
                ]);
            }
            s.extend([
                Ins::Branch(avm::OP_BRANCH_ALWAYS, 1),
                Ins::Label(2),
                Ins::Op(OP_END),
            ]);
            s
        };
        let a = avm::assemble(&body(false), 0, &[]).unwrap();
        let b = avm::assemble(&body(true), 0, &[]).unwrap();
        assert_eq!(a.bytes.len(), b.bytes.len());
        assert_eq!(
            avm::check_stream(&a.bytes, 0, 0).unwrap(),
            avm::check_stream(&b.bytes, 0, 0).unwrap()
        );
    }

    #[test]
    fn requires_the_set_register_shape() {
        let mut c = loop_code();
        c[0x12] = 0x17; // Pop instead of SetRegister
        assert!(find(&c).is_empty());
        let mut c = loop_code();
        c[0x13] = 1; // non-zero padding: not an instruction boundary we decoded
        assert!(find(&c).is_empty());
    }
}
