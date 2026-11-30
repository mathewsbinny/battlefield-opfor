//! The one pointer-validity rule every level-fix guard uses (round HK1b).
//!
//! `OPFOREngine.exe` is linked `/LARGEADDRESSAWARE`, so on 64-bit Windows the game's heap, its D3D and Havok
//! allocations and its thread stacks can sit anywhere in `0x00010000 .. 0xFFFE0000`: above 0x7FFF0000 (the classic 2 GB
//! line), and below 0x01000000 / 0x02000000 / 0x00400000 (low heap blocks). HK0 found guards in all five files that
//! called such memory bad and then dropped free lists, truncated names, inserted duplicate trie nodes, skipped valid
//! LODs and bodies and rerouted allocations. Every guard now tests the same range, [`PTR_MIN`] .. [`PTR_END`], and
//! leaves "is it really there" to the readable check ([`readable`] / the `opfor_is_bad_*` helpers, which no longer
//! trust any range without asking): there is no fast path that accepts a pointer unchecked because of where it is.

#![allow(dead_code)]

use std::ffi::c_void;

/// The lowest address that can hold an object (the 64 KB below it is never mapped on Windows).
pub const PTR_MIN: usize = 0x0001_0000;
/// One past the highest user address a large-address-aware 32-bit process can use on 64-bit Windows
/// (MmHighestUserAddress 0xFFFEFFFF; the last 64 KB is never allocated).
pub const PTR_END: usize = 0xFFFE_0000;

/// In the user range: `PTR_MIN <= p` and `p + len <= PTR_END`.
#[must_use]
pub const fn in_user_range(p: usize, len: usize) -> bool {
    p >= PTR_MIN && p <= PTR_END && len <= PTR_END - p
}

/// In the user range and aligned to `align` (a power of two).
#[must_use]
pub const fn plausible(p: usize, len: usize, align: usize) -> bool {
    in_user_range(p, len) && (p & (align - 1)) == 0
}

#[cfg(target_arch = "x86")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn IsBadReadPtr(ptr: *const c_void, len: usize) -> i32;
}

/// Plausible and readable now (`len` bytes).
#[cfg(target_arch = "x86")]
#[must_use]
pub fn readable(p: usize, len: usize) -> bool {
    in_user_range(p, len.max(1)) && unsafe { IsBadReadPtr(p as *const c_void, len.max(1)) } == 0
}

/// The asm guards' readable check: `push R; call {chk}; cmp dword ptr [esp], 0; lea esp, [esp + 4]; jne <reject>`.
/// It replaces the pushed pointer with 1 (bad) or 0 (readable) and keeps every register and the flags.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
pub unsafe extern "C" fn opfor_ptr_bad_slot() {
    std::arch::naked_asm!(
        "pushfd",
        "pushad",
        "push dword ptr [esp + 40]", // the pointer (pushad 32 + pushfd 4 + the return address 4)
        "call {bad}",
        "add esp, 4",
        "mov dword ptr [esp + 40], eax",
        "popad",
        "popfd",
        "ret",
        bad = sym opfor_ptr_bad,
    );
}

#[cfg(target_arch = "x86")]
extern "C" fn opfor_ptr_bad(p: usize) -> u32 {
    u32::from(!readable(p, 4))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HK0 bug 8: valid large-address-aware and low-heap memory is not "bad".
    #[test]
    fn the_whole_laa_user_range_is_plausible() {
        for p in [
            0x0001_0000,
            0x0020_0000,
            0x00FF_FFF0,
            0x01FF_0000,
            0x7FFF_0000,
            0x8000_0000,
            0xC000_0000,
            0xFFFD_FFF0,
        ] {
            assert!(plausible(p, 16, 4), "0x{p:08X}");
        }
        for p in [0, 0x10, 0xFFFF, 0xFFFE_0000, 0xFFFF_FFF0] {
            assert!(!plausible(p, 4, 4), "0x{p:08X}");
        }
        assert!(!plausible(0x0040_0002, 4, 4), "misaligned");
        assert!(!in_user_range(0xFFFD_FFFC, 8), "runs past the end");
    }

    #[cfg(target_arch = "x86")]
    #[test]
    fn readable_asks_the_memory() {
        let x = [1u32; 4];
        assert!(readable(x.as_ptr() as usize, 16));
        assert!(!readable(0x20, 4));
        assert_eq!(opfor_ptr_bad(x.as_ptr() as usize), 0);
        assert_eq!(opfor_ptr_bad(0xFFFE_8000), 1);
    }
}
