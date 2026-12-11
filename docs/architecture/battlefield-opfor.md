# battlefield-opfor

**Status:** written; checked 2026-11-28 (KB1).

**Current truth (2026-11-28, main 38085e2).** A pure-Rust workspace that builds a four-era client: BF1943, BFBC2
Vietnam, BFBC1 and BFBC2, run in the BFBC2 PC engine (Frostbite 1.5, build 795745). First commit 2026-11-26. MIT
(`LICENSE` and `CREDITS.md` since bfo-fix3, 2026-11-27).

## Binaries and crates
| Crate | Binary | Bits | What |
|---|---|---|---|
| `opfor-launcher` | `OPFOR.exe` | 64 | the 4-blade hub (egui, `ui_hub()`), art in `modules/hub` |
| `opfor-setup` | `Setup.exe` | 64 | the setup and porting wizard (native Win32 dialogs); stages BFBC2 read-only (Rome's DLLs no longer staged, bfo-fix3), ports BFBC1 and BF1943, deploys the host |
| `opfor-cli` | `opfor-cli.exe` | 64 | staging, porting, UI / input parity, cache and hub tools, stock-MP AI authoring; links xenolith's MIT crates |
| `opfor-host` | `OPFOREngine.exe` | 32 | the engine host: maps BFBC2Game.exe, import overrides (VFS, network guard, user data), menus, prompts, aimer, air raid, SP launcher, the start-queue hook, `levelfix/` guards |
| ~~`opfor-dll`~~ | ~~`dinput8.dll`~~ | 32 | **retired** (round HK1a, 2026-11-28): removed from the workspace; Setup deletes a deployed copy, and the host loads the system's DINPUT8 ([trail](../engine/host-patching/opfor-dll.md)) |
| `opfor-vfs` | (library) | - | the per-era path router, the 4-mode table, the `package.mft` merger |
| `opfor-apt` | (library) | - | the APT BIGF reader / writer, big- to little-endian `.const` conversion, the hub generator |

Also in the repository: `config/` (the tracked ini defaults; XM1's branch untracks `launch.ini` and ships
`launch.ini.example`), `docs/` (this knowledge base) and `tools/docs_check.py` (the KB's link, anchor and hygiene
checker, KB1).

## Folders at run time (not committed)
`config/` (opfor.ini, display.ini, launch.ini, maps.ini), `user/` (profile, stats, logs), `cache/` (merged
`package.mft`, `bundleManifest`, startup and overlay bundles), `ledger/` (module state, the install ledger, the
step cache and `pre-install.tsv`, the folder as it was before the first install: `opfor-cli uninstall --era all`
returns the folder to it, `--keep-settings` keeping `config/*.ini` and `user/` but its logs; `--era <era>` takes one
era out through its step owners `opfor:<era>:<step>`; README, "Uninstall"),
`engine/` (the staged stock
engine and data), `modules/<era>/`, `utility/` (`opfor-cli.exe`, `xenolith.exe`). The game's own user data
(settings, key bindings, screenshots) goes to `<Documents>/Battlefield OPFOR/<BFBC2 | BFBC1 | BF1943>` (bfo-fix3).
The `.gitignore` keeps all of these, every binary and every game format out of the repository.

## What the README claims, and what is true
The README describes the target state. Checked against the code and the research on 2026-11-28:

| README claim | Finding | State | Source |
|---|---|---|---|
| per-era save isolation through the Documents redirect | bfo-fix3 (7de94c9) redirects `SHGetSpecialFolderPathA` / `SHGetFolderPathW`, the `ROME\Game` registry key and the `BFBC2...` named objects per era (`crates/opfor-host/src/userdata.rs`). The README still names `imports.rs` and `Documents\Project OPFOR\`; the folder is now `Battlefield OPFOR` | **fixed**; README text stale | MV0, bfo-fix3 |
| BF1943 runs its native APT main menu | the default BF1943 bundle was BFBC2's movie set re-skinned; bfo-fix routed the native Xbox menu (switchable) | **fixed** | XBM0 K2, bfo-fix |
| era-gated guards, 272 / 272 on BFBC1 | the guards pass; bfo-fix3 added OPFOR's missing guards; the three-repo plan still asks for a triage of all of them | triage **queued** | three-repo plan, HK0 |
| network isolation | the Winsock imports are by ordinal, so the name-matched hooks never installed; bfo-fix3 (5c978fd) matches every import by its resolved address | **fixed** | MV0, bfo-fix3 |
| BFBC1 Gunrack staged | its shaders are donors and its meshes still Xbox format, so it draws nothing | open: SC1 **issued**, GRK0-GRK4 queued | CA0, XB3D0 |

See [../issues/README.md](../issues/README.md) and [../issues/contradictions.md](../issues/contradictions.md) (K2).

## Recent work
| Round | State | What |
|---|---|---|
| bfo-fix | merged 56599de (2026-11-27) | the mouse hit-test rebuilt, BF1943's native Xbox menu routed, BF1943 fonts with textures, Setup deploys the host, DICE's BIGF layout, the BF1943 `changeResolution` deadlock |
| bfo-fix2 | merged a44eb3c | boot resolution deferred and the window thread's queue pumped, BFBC1's NaN loop guard and a no-mouse variant, the intro watchdog and console handshake, dispatcher logging, CA0's fixes |
| KB0 | merged c0750e6 | this knowledge base, and project-opfor-bfbc2's documents moved in |
| bfo-fix3 | merged 4036e32 | MV0's safety list: the network guard by resolved address (ordinals included), per-era user data, CREDITS / LICENSE, the start-queue hook at 0x951E00 and the `[dev]` trigger, OPFOR's missing engine guards, CA0's leftovers, small fixes; the licence logic deferred |
| XM0 | merged 631ab54 | docs only (the KB's suite version, the README's xenolith link) |
| DOC1 | merged b5cd19f | KB character fixes, links to the KB's own copies, the `<private>` placeholder |
| HK0 | merged 38085e2 | the host-patching trail ([../engine/host-patching/README.md](../engine/host-patching/README.md)) and its report; the suite half (the patch-site table) is on the suite's unmerged `hk0` branch |
| bfo-fix4 | **issued** | the window thread on the engine's own message pump (BFBC1's InMenu hang), the display mode read as f32, exit diagnostics, BF1943's own HUD config and icons, a nested guard dropped |
| HK1 | **issued** | HK0's fix plan: the UI frame hook, the level-era parser, the era setter's caller check; the `opfor-dll` crate removed |
| XM1 | **issued** | CI, the toolchain pin (Rust 1.100.0, i686), the lock without the local patch, `launch.ini` as a template, router tests on a temp root |
| SC1 (`bfo-shaders`) | **issued** | shader databases built by xenolith in the install (work in progress), with xenolith's `sc1` branch |
| DA0 | **issued** | `opfor-cli` finds the BFBC1 disc image through the suite's data root |

## Sources
- `README.md`, `Cargo.toml`, `.gitignore`, `crates/*` (this repository).
- `git log` of main and the round branches (2026-11-26 to 2026-11-28).
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md), [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md), [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md), [XB3D0 report](../research/rounds/XB3D0_REPORT_2026-11-27.md), [HK0 report](../research/rounds/HK0_REPORT_2026-11-27.md).
- [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md).
- [OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](../research/bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md).
