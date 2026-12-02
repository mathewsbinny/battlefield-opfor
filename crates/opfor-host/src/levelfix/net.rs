//! `net` subsystem compatibility guards for `opfor-host`.
//! All 31 legacy BFBC1-only `net` guards recorded 0 hits across the 15-level BFBC1 telemetry sweep
//! and were retired.
#![allow(dead_code, non_snake_case, unused_imports)]

use opfor_vfs::ModeId;

pub(super) unsafe fn install(mode: ModeId) -> usize {
    let _ = mode;
    0
}
