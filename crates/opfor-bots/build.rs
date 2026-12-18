//! Build script for `opfor_bots.dll` (round HOST-11).
//!
//! On i686: a fixed preferred base above the game's image and the host's arena (`opfor_bots_abi::DLL_BASE`,
//! 0x10000000; the relocations stay, so the loader can still move it if that range is taken, and the host refuses
//! it at or below the game's image end) and `/SAFESEH:NO` like the host, whose SEH guards the DLL's game-memory
//! reads go through.
//!
//! Round BOT-PERF-0b: the `nemesis-prof` feature (nemesis's phase timers, for `perf_tests` only) is refused in a
//! release build for the game's target (i686) unless `BOT_PERF_PROF=1` is set, so an `--all-features` release build
//! can never produce a game DLL with the timers on (clock reads and atomics on the server thread). Elsewhere (check,
//! clippy, an IDE with all features, debug builds) it is a warning only.

use std::env;

fn main() {
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    println!("cargo:rerun-if-env-changed=BOT_PERF_PROF");
    if env::var_os("CARGO_FEATURE_NEMESIS_PROF").is_some() && env::var("BOT_PERF_PROF").as_deref() != Ok("1") {
        let game_build =
            env::var("PROFILE").as_deref() == Ok("release") && target_os == "windows" && target_arch == "x86";
        if game_build {
            panic!(
                "opfor-bots: the nemesis-prof feature is for the bot step benchmark only (never a game build); \
                 set BOT_PERF_PROF=1 to build it"
            );
        }
        println!("cargo:warning=opfor-bots: nemesis-prof is on (bench timers); never ship this build");
    }
    if target_os == "windows" && target_arch == "x86" {
        println!("cargo:rustc-cdylib-link-arg=/BASE:0x10000000");
        println!("cargo:rustc-cdylib-link-arg=/DYNAMICBASE:NO");
        println!("cargo:rustc-cdylib-link-arg=/LARGEADDRESSAWARE");
        println!("cargo:rustc-cdylib-link-arg=/SAFESEH:NO");
    }
}
