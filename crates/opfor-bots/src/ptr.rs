//! The one pointer-range rule of the bot DLL (round BOTSPAWN-ERAS), the same as the host's `levelfix::ptr` (HK1b).
//!
//! `OPFOREngine.exe` is linked `/LARGEADDRESSAWARE`, so on 64-bit Windows the game's heap can sit anywhere in
//! `0x00010000 .. 0xFFFE0000`. Before this round the DLL called every object above 0x7FFF0000 (the classic 2 GB line)
//! bad. BFBC2's levels stay below that line, but BF1943's and BFBC1's levels load their server objects above it
//! (HOST-11-LIVE's Wake session shows a HUD at 0x95AAA290): the spawn manager, the team kit table, kits and spawn
//! entities read as missing, so no bot spawned and no capture point was found. The range says only "could be an
//! object"; the reads that follow stay fault-guarded.

/// The lowest address that can hold an object (the 64 KB below it is never mapped on Windows).
pub const PTR_MIN: usize = 0x0001_0000;
/// The highest user address a large-address-aware 32-bit process can use on 64-bit Windows, rounded down to 64 KB
/// (MmHighestUserAddress 0xFFFEFFFF; the last 64 KB is never allocated).
pub const PTR_MAX: usize = 0xFFFE_0000;

/// Whether `p` can be a game object: `PTR_MIN <= p <= PTR_MAX`.
#[must_use]
pub const fn is_user_ptr(p: usize) -> bool {
    p >= PTR_MIN && p <= PTR_MAX
}

/// Whether `vt` can be a game vtable: inside the game image's `.rdata` (0x01405000..=0x014EF10F of `BFBC2Game.exe`,
/// docs/dev/reference/host-patches/levelfix-vo.md), where every vtable lives. Round REVIEW-SP1 SF2: `.text` and
/// `.data` words are no vtables (a freed object's first word in either would have its slots called).
#[must_use]
pub const fn is_game_vtable(vt: usize) -> bool {
    vt >= 0x0140_5000 && vt <= 0x014E_F10F
}

/// Whether `f` can be a game function: inside the game image's code (0x00400000..=0x01400000). Round STALE-PTR-1: a
/// vtable slot read from a freed object can hold any word, a stack address too (live k2_mp001cq: a DEP fault on the
/// main thread's stack at 0x01F9DD60 inside a guarded call); never call one outside the code.
#[must_use]
pub const fn is_game_code(f: usize) -> bool {
    f >= 0x0040_0000 && f <= 0x0140_0000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_game_image_words_are_called() {
        assert!(is_game_vtable(0x0146_4268) && is_game_code(0x0065_9400));
        for f in [0x01F9_DD60usize, 0x1C00_6C00, 0x1000_0000, 0, 0x01D2_0001] {
            assert!(!is_game_code(f), "{f:#X}");
        }
        assert!(!is_game_vtable(0x1C00_6BF0));
        // .rdata only: not the code, not .data (round REVIEW-SP1 SF2)
        assert!(is_game_vtable(0x0141_88D8) && is_game_vtable(0x0140_5000) && is_game_vtable(0x014E_F10F));
        for vt in [0x0065_9400usize, 0x0140_4FFC, 0x014E_F110, 0x01D2_0000] {
            assert!(!is_game_vtable(vt), "{vt:#X}");
        }
    }

    #[test]
    fn objects_above_the_2_gb_line_are_objects() {
        // HOST-11-LIVE's Wake session: a HUD at 0x95AAA290.
        assert!(is_user_ptr(0x95AA_A290));
        assert!(is_user_ptr(0x7FFF_0001));
        assert!(is_user_ptr(0x8000_0000));
        assert!(is_user_ptr(PTR_MAX));
    }

    #[test]
    fn bfbc2_range_is_unchanged() {
        // Everything the old 0x10000..=0x7FFF0000 rule accepted is still accepted.
        for p in [0x1_0000, 0x0040_0000, 0x1258_A8D0, 0x5D42_6E50, 0x7FFF_0000] {
            assert!(is_user_ptr(p), "{p:#X}");
        }
    }

    #[test]
    fn null_low_and_top_addresses_are_not() {
        for p in [0, 0x2, 0xFFFF, PTR_MAX + 1, 0xFFFF_0000, 0xFFFF_FFFF] {
            assert!(!is_user_ptr(p), "{p:#X}");
        }
    }
}
