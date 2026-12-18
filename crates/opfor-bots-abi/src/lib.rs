//! The boundary between `OPFOREngine.exe` (opfor-host) and `opfor_bots.dll` (opfor-bots), round HOST-11.
//!
//! The bot code (Nemesis, causeway, the host's bot bridge and the `[dev]` AI runtime hooks) lives in a DLL that
//! loads above the game's image, so the host's own image stays small enough to end below `0x00400000`, where
//! `BFBC2Game.exe` is mapped. Both sides run in one process, on the game's threads: the bots run on the same tick.
//!
//! Only `#[repr(C)]` tables of `extern "C"` function pointers and plain integers / pointers cross the boundary; no
//! Rust std type does (each image has its own copy of std). Text crosses as pointer + length (UTF-8 for log text,
//! UTF-16 for paths). The host fills [`HostServices`] and calls the DLL's [`INIT_EXPORT`]; the DLL checks the
//! version and size and returns its [`BotsApi`], which the host checks the same way. A missing DLL, a missing
//! export or a mismatch is logged by the host and the bots stay off: no crash.

#![no_std]

use core::ffi::c_void;

/// Bumped on any change to either table (a field added, removed, reordered or retyped).
pub const ABI_VERSION: u32 = 2;

/// The DLL's file name, beside `OPFOREngine.exe`.
pub const DLL_NAME: &str = "opfor_bots.dll";

/// The DLL's one export (NUL-terminated for `GetProcAddress`): an [`InitFn`].
pub const INIT_EXPORT: &[u8] = b"opfor_bots_init\0";

/// The DLL's preferred base: above the game's image (`0x00400000..0x01D13000`) and the host's arena and resources
/// that follow it. The host refuses the DLL if the loader put it at or below the end of the game's image.
pub const DLL_BASE: usize = 0x1000_0000;

/// The end of `BFBC2Game.exe`'s image (build 795745): the DLL must load above it.
pub const GAME_IMAGE_END: usize = 0x01D1_3000;

/// An SEH filter (the host's `levelfix::seh::Filter`): (its context, exception code, faulting address) -> handle it
/// (non-zero: resume after the guarded call) or not.
pub type SehFilter = unsafe extern "C" fn(ctx: *mut c_void, code: u32, addr: usize) -> u32;

/// The body of a guarded call: its context -> its result.
pub type SehBody = unsafe extern "C" fn(ctx: *mut c_void) -> usize;

/// What the host gives the DLL. Every pointer is valid for the life of the process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HostServices {
    /// [`ABI_VERSION`].
    pub abi_version: u32,
    /// `size_of::<HostServices>()`.
    pub size: u32,
    /// Queue one line (UTF-8) for the host log.
    pub log_line: unsafe extern "C" fn(msg: *const u8, len: usize),
    /// The host's `hooks::install_detour`: the trampoline, or null when the prologue didn't match.
    pub install_detour: unsafe extern "C" fn(
        target: usize,
        prologue: *const u8,
        prologue_len: usize,
        detour: *const c_void,
    ) -> *const c_void,
    /// The host's `levelfix::seh::call`: the body's result in the low 32 bits; the high 32 bits are non-zero when
    /// the body faulted.
    pub seh_call: unsafe extern "C" fn(
        body: SehBody,
        ctx: *mut c_void,
        filter: Option<SehFilter>,
        filter_ctx: *mut c_void,
    ) -> u64,
    /// The active era's kit count from the host's mode state; 0 when the state is unavailable (locked or unset).
    pub active_kit_count: unsafe extern "C" fn() -> u32,
    /// The active era (`opfor_vfs::ModeId as u32`); `u32::MAX` when the state is unavailable.
    pub active_mode: unsafe extern "C" fn() -> u32,
    /// The last start type (`start_queue::last_start_type`): writes it and returns true, or false for none.
    pub last_start_type: unsafe extern "C" fn(out: *mut i32) -> bool,
    /// The profile's redirected Documents folder (`userdata::active_documents`) as UTF-16 into `buf`: its length,
    /// 0 for none; a length over `cap` means the buffer was too small and nothing was written.
    pub active_documents: unsafe extern "C" fn(buf: *mut u16, cap: usize) -> usize,
    /// Round BOT-15 (ABI 2): queue a BF1943 landing craft cradle release for the spawner within 4 m of the boat at
    /// Frostbite position `pos` (3 floats), as the human driver's throttle does; false when the queue is full or
    /// the host cannot take it.
    pub request_lcvp_release: unsafe extern "C" fn(pos: *const f32) -> bool,
}

/// What the DLL gives the host. Every pointer is valid for the life of the process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BotsApi {
    /// [`ABI_VERSION`].
    pub abi_version: u32,
    /// `size_of::<BotsApi>()`.
    pub size: u32,
    /// `ai_runtime::install` (the `[dev]` AI hooks and the Nemesis bridge) with the OPFOR root (UTF-16): the
    /// number of hooks installed.
    pub install: unsafe extern "C" fn(root: *const u16, len: usize) -> usize,
    /// `ai_runtime::dump_unit_counters` with its reason (UTF-8).
    pub dump_unit_counters: unsafe extern "C" fn(reason: *const u8, len: usize),
    /// `opfor_nemesis::observe_local_human_player`.
    pub observe_local_human_player: unsafe extern "C" fn(player: usize),
    /// `opfor_nemesis::record_team_kit`.
    pub record_team_kit: unsafe extern "C" fn(team: i32, kit: i32, ptr: usize),
    /// `opfor_nemesis::set_active_era_mode` (`opfor_vfs::ModeId as u32`).
    pub set_active_era_mode: unsafe extern "C" fn(mode: u32),
    /// `opfor_nemesis::on_mp_round_finalize`: a multiplayer round's end (the host's 0x86FAD0 hook, ROUND-END-STATS).
    pub on_mp_round_finalize: unsafe extern "C" fn(),
}

/// The DLL's [`INIT_EXPORT`]: null when `host` is null or of another version or size.
pub type InitFn = unsafe extern "C" fn(host: *const HostServices) -> *const BotsApi;

/// `size_of::<T>()` as the tables' `size` field.
#[must_use]
pub const fn table_size<T>() -> u32 {
    core::mem::size_of::<T>() as u32
}

/// Whether a table header (version, size) matches this build's.
#[must_use]
pub const fn header_matches<T>(abi_version: u32, size: u32) -> bool {
    abi_version == ABI_VERSION && size == table_size::<T>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_match_only_this_build() {
        assert!(header_matches::<HostServices>(
            ABI_VERSION,
            table_size::<HostServices>()
        ));
        assert!(!header_matches::<HostServices>(
            ABI_VERSION + 1,
            table_size::<HostServices>()
        ));
        assert!(!header_matches::<BotsApi>(ABI_VERSION, table_size::<BotsApi>() + 4));
    }

    #[test]
    fn the_dll_base_is_above_the_game() {
        const { assert!(DLL_BASE > GAME_IMAGE_END) };
        const { assert!(DLL_BASE.is_multiple_of(0x1_0000)) };
        assert_eq!(INIT_EXPORT.last(), Some(&0));
    }
}
