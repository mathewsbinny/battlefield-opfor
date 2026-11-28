# battlefield-opfor

**Current truth (2026-11-27, main a44eb3c).** A pure-Rust workspace that builds a four-era client: BF1943, BFBC2
Vietnam, BFBC1 and BFBC2, run in the BFBC2 PC engine (Frostbite 1.5, build 795745). First commit 2026-11-26.

## Binaries and crates
| Crate | Binary | Bits | What |
|---|---|---|---|
| `opfor-launcher` | `OPFOR.exe` | 64 | the 4-blade hub (egui, `ui_hub()`), art in `modules/hub` |
| `opfor-setup` | `Setup.exe` | 64 | the setup and porting wizard (native Win32 dialogs); stages BFBC2 read-only, ports BFBC1 and BF1943 |
| `opfor-cli` | `opfor-cli.exe` | 64 | staging, porting, UI / input parity, cache and hub tools |
| `opfor-host` | `OPFOREngine.exe` | 32 | the engine host: maps BFBC2Game.exe, import overrides, menus, prompts, aimer, air raid, SP launcher, save isolation, `levelfix/` guards |
| ~~`opfor-dll`~~ | ~~`dinput8.dll`~~ | 32 | **retired** (round HK1a, 2026-11-28): removed from the workspace; Setup deletes a deployed copy, and the host loads the system's DINPUT8 ([trail](../engine/host-patching/opfor-dll.md)) |
| `opfor-vfs` | (library) | - | the per-era path router, the 4-mode table, the `package.mft` merger |
| `opfor-apt` | (library) | - | the APT BIGF reader / writer, big- to little-endian `.const` conversion, the hub generator |

## Folders at run time (not committed)
`config/` (opfor.ini, display.ini, launch.ini, maps.ini), `user/` (profile, stats, logs), `cache/` (merged
`package.mft`, `bundleManifest`, startup and overlay bundles), `ledger/` (module state), `engine/` (the staged stock
engine and data), `modules/<era>/`, `utility/` (`opfor-cli.exe`, `xenolith.exe`). The `.gitignore` keeps all of
these, every binary and every game format out of the repository.

## What the README claims, and what the research found
The README describes the target state. The 2026-11-27 research and live runs qualify several claims:

| README claim | Finding | Source |
|---|---|---|
| per-era save isolation through the Documents redirect | probably misses the game's real lookup (`SHGetSpecialFolderPathA`); no registry, mutex or window-name redirect | MV0 |
| BF1943 runs its native APT main menu | the default BF1943 bundle was BFBC2's movie set re-skinned; the native Xbox menu was routed by bfo-fix (switchable) | XBM0 K2, bfo-fix |
| era-gated guards, 272 / 272 on BFBC1 | the guards pass, but the three-repo plan asks for a triage of all 272 | three-repo plan |
| network isolation | the Winsock hooks never install (ordinal imports) | MV0 |
| BFBC1 Gunrack staged | its shaders are donors and its meshes are still Xbox format, so it draws nothing | CA0, XB3D0 |

See [../issues/README.md](../issues/README.md) and [../issues/contradictions.md](../issues/contradictions.md).

## Recent work
- bfo-fix (merged 56599de): the mouse hit-test rebuilt, BF1943's native Xbox menu routed, BF1943 fonts with textures,
  Setup deploys the host, DICE's BIGF layout, the BF1943 `changeResolution` deadlock.
- bfo-fix2 (merged a44eb3c): boot resolution deferred and the window thread's queue pumped, BFBC1's NaN loop guard and
  a no-mouse variant, the intro watchdog and console handshake, dispatcher logging, CA0's fixes (BFBC1 menu config,
  `pacific_menuConfig`, BFBC1 bundle stacking, no cross-era router fall-through, BFBC1 font map).
- bfo-fix3: **issued** (the import loader, the host's import overrides and an ini module are being changed; scope
  **to confirm**, probably MV0's network guard).
- bfo-shaders: **issued** as the shader coverage round SC1 (**to confirm**: the worktree has a provenance stage only).

## Sources
- `README.md`, `Cargo.toml`, `.gitignore`, `crates/*` (this repository).
- `git log` of main (2026-11-26 to 2026-11-27).
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md), [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md), [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md), [XB3D0 report](../research/rounds/XB3D0_REPORT_2026-11-27.md).
- [OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](../research/bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md).
