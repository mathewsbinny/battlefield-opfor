//! Build script for `opfor_bots.dll` (round HOST-11).
//!
//! On i686: a fixed preferred base above the game's image and the host's arena (`opfor_bots_abi::DLL_BASE`,
//! 0x10000000; the relocations stay, so the loader can still move it if that range is taken, and the host refuses
//! it at or below the game's image end) and `/SAFESEH:NO` like the host, whose SEH guards the DLL's game-memory
//! reads go through.

use std::env;

fn main() {
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" && target_arch == "x86" {
        println!("cargo:rustc-cdylib-link-arg=/BASE:0x10000000");
        println!("cargo:rustc-cdylib-link-arg=/DYNAMICBASE:NO");
        println!("cargo:rustc-cdylib-link-arg=/LARGEADDRESSAWARE");
        println!("cargo:rustc-cdylib-link-arg=/SAFESEH:NO");
    }
}
