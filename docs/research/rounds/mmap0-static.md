# MMAP0: BFBC1 3D Minimap Static Analysis

Verified against `engine/frostbite.bin` (BFBC2 PC build 795745) and `crates/opfor-host/src/pacific.rs`.

## Key Findings

1. **`bfo-fix3` `MinimapTexture` vs Mode 1:**
   - When a BFBC1 level description carries a `MinimapTexture` reference, Frostbite's HUD minimap selects the 2D texture draw path (`mode 0`) unless mode `1` (3D minimap camera render) is explicitly activated by the HUD movie or setter.
   - `MMAP1` therefore needs to clear/gate `MinimapTexture` or force mode `1` on the target test level while keeping the 2D texture fallback for levels not yet converted.
2. **Verified Module Hooks (`0x00921CDB` & `0x00921CF7`):**
   - `0x00921CDB`: `8B 0D A8 4C 9A 01 57 6A 01 E8 B7 88 65 00 8B C8` — loads `UI_MANAGER_GLOBAL` (`0x019A4CA8`), passes texture slot `1` (map image draw). `pacific.rs` only intercepts this when `pacific_active()` (`ModeId::Bf1943`), so BFBC1 mode-1 is untouched.
   - `0x00921CF7`: `8B 0D A8 4C 9A 01 6A 04 E8 9C 88 65 00 8B C8 E8` — combat-area overlay draw (slot `4`, jumps to `0x00921E29` when bypassed). Again gated strictly on `pacific_active()` in `pacific.rs`, leaving BFBC1's combat-area and 3D minimap path clean.
3. **HUD Setter Camera & Size Writes:**
   - HUD extern setter vtable slot `0x0142B7C8` (`0x00758590`, `sub esp, 0x28; mov eax, [esp+0x2C]`) handles `minimapSize` (case `0x61`, guarded in `console_hud::guard_minimap_size`) and `zoomMinimap` / `enableMinimap` (passed through `era_ui.rs` on `0x007764F0`).
4. **Readiness for `MMAP1`:**
   - No `pacific.rs` hook interferes with BFBC1. `MMAP1` can enable mode 1 cleanly on one BFBC1 level once its 3D minimap scene/camera shader is staged.
