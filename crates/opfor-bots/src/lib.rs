//! `opfor_bots.dll`: the bot code of the re-hosted engine (round HOST-11).
//!
//! The Nemesis bridge (`opfor_nemesis`), causeway navigation (`causeway_nav`, `causeway_events`), the legacy
//! Kynogon route graph (`hpd_nav`), squads, seats, the roster, the mode-state feed and the `[dev]` AI runtime
//! hooks (`ai_runtime`) moved here from `OPFOREngine.exe`, whose image must end below `0x00400000` where
//! `BFBC2Game.exe` is mapped. The DLL loads above the game's image, in the same process: its detours run on the
//! game's threads, on the same tick as before. The host's services come in through [`opfor_bots_abi::HostServices`]
//! (see `host`); the host calls in through the [`opfor_bots_abi::BotsApi`] this DLL's one export returns.

#![cfg_attr(
    not(target_arch = "x86"),
    allow(
        dead_code,
        unused_assignments,
        unused_imports,
        unused_mut,
        unused_variables,
        unsupported_calling_conventions
    )
)]

mod ai_runtime;
mod aim_audit;
mod area_guard;
mod awareness_audit;
mod bot_roster;
mod bot_seats;
mod bot_squads;
mod causeway_events;
mod causeway_nav;
#[cfg(test)]
mod causeway_tests;
mod combat_log;
#[cfg(test)]
mod contract_tests;
mod craft;
mod fall_watch;
mod host;
mod host_contract;
mod hpd_nav;
mod hpd_world;
mod loadout;
mod mcom_watch;
mod mode_state;
mod opfor_nemesis;
#[cfg(test)]
mod perf_tests;
mod pose_ctl;
mod ptr;
mod scavenge;
mod shot_stats;
mod team_balance;
mod turret;
mod vehicle_weapons;
mod weapon_select;
mod weapon_state;

use opfor_bots_abi::{BotsApi, HostServices, header_matches, table_size};

static API: BotsApi = BotsApi {
    abi_version: opfor_bots_abi::ABI_VERSION,
    size: table_size::<BotsApi>(),
    install: api_install,
    dump_unit_counters: api_dump_unit_counters,
    observe_local_human_player: api_observe_local_human_player,
    record_team_kit: api_record_team_kit,
    set_active_era_mode: api_set_active_era_mode,
    on_mp_round_finalize: api_on_mp_round_finalize,
};

/// The DLL's one export ([`opfor_bots_abi::InitFn`]): keeps the host's services and returns the bot API; null when
/// `host` is null or of another ABI version or size.
///
/// # Safety
/// `host` is null or points to a [`HostServices`] valid for the life of the process.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn opfor_bots_init(host: *const HostServices) -> *const BotsApi {
    if host.is_null() {
        return std::ptr::null();
    }
    // read the header first: a host of another version may have a shorter table
    let (version, size) = unsafe { ((*host).abi_version, (*host).size) };
    if !header_matches::<HostServices>(version, size) {
        return std::ptr::null();
    }
    host::set(unsafe { *host });
    &raw const API
}

/// UTF-8 from the boundary (pointer + length).
///
/// # Safety
/// `p` points to `len` readable bytes (or `len` is 0).
unsafe fn utf8<'a>(p: *const u8, len: usize) -> std::borrow::Cow<'a, str> {
    if p.is_null() || len == 0 {
        return "".into();
    }
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(p, len) })
}

unsafe extern "C" fn api_install(root: *const u16, len: usize) -> usize {
    let wide = if root.is_null() || len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(root, len) }
    };
    let root = host::path_from_wide(wide);
    unsafe { ai_runtime::install(&root) }
}

unsafe extern "C" fn api_dump_unit_counters(reason: *const u8, len: usize) {
    ai_runtime::dump_unit_counters(&unsafe { utf8(reason, len) });
}

unsafe extern "C" fn api_observe_local_human_player(player: usize) {
    #[cfg(target_arch = "x86")]
    opfor_nemesis::observe_local_human_player(player);
}

unsafe extern "C" fn api_record_team_kit(team: i32, kit: i32, ptr: usize) {
    opfor_nemesis::record_team_kit(team, kit, ptr);
}

unsafe extern "C" fn api_set_active_era_mode(mode: u32) {
    if let Some(m) = host::mode_from_u32(mode) {
        opfor_nemesis::set_active_era_mode(m);
    }
}

unsafe extern "C" fn api_on_mp_round_finalize() {
    opfor_nemesis::on_mp_round_finalize();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_refuses_a_null_or_foreign_host() {
        assert!(unsafe { opfor_bots_init(std::ptr::null()) }.is_null());
        // a table of another version: only its header is read
        let header = [opfor_bots_abi::ABI_VERSION + 1, table_size::<HostServices>()];
        assert!(unsafe { opfor_bots_init(header.as_ptr().cast()) }.is_null());
        let header = [opfor_bots_abi::ABI_VERSION, 8];
        assert!(unsafe { opfor_bots_init(header.as_ptr().cast()) }.is_null());
    }

    #[test]
    fn the_api_header_is_this_build_s() {
        assert!(header_matches::<BotsApi>(API.abi_version, API.size));
    }
}
