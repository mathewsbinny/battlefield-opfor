//! Shared Option B Virtual Filesystem (VFS) router, 4-mode engine table,
//! module manifest discovery, and `package.mft` cache merger.
//!
//! Designed with zero external dependencies so it compiles identically for
//! both 32-bit (`i686-pc-windows-msvc` `dinput8.dll`) and 64-bit (`OPFOR.exe`
//! launcher and `opfor-cli`).

pub mod aimer_sets;
pub mod cli_spec;
pub mod commands;
pub mod config;
pub mod game_tier;
pub mod gfx;
pub mod inputmap;
pub mod kitsets;
pub mod launch_ini;

pub mod manifest;
pub mod modes;
pub mod router;
pub mod userdata;

pub use aimer_sets::AimerSet;
pub use commands::{CommandDisplay, CommandSettings};
pub use config::{ensure_launch_ini, launch_ini_path};
pub use launch_ini::LaunchIni;
pub use manifest::{ModuleManifest, discover_modules, merge_bundle_manifest, merge_package_mft};
pub use modes::{EraId, ModeId, ModeSpec, ModeTable};
pub use router::{VfsResolution, VfsRouter};
