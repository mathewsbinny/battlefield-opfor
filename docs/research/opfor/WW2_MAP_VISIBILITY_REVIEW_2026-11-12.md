# WW2 map combat-area shading — 2026-11-12

> **KB1 (2026-11-28):** current (C13). 0x921420, 0x921680, 0x921E01, 0x921CF7 and 0x921E29 rechecked against DC0 and the patch-site table on 2026-11-28; battlefield-opfor's host carries the same skip, gated on the session era ([../../engine/host-patching/era-menus.md](../../engine/host-patching/era-menus.md)). The activation fix followed the same day ([WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md](WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md)). Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23).

> Origin: project-opfor-bfbc2 `research/WW2_MAP_VISIBILITY_REVIEW_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The user wants the full map visible on the pause and loading screens, without blacking out the portion outside the playable area. This follows the request to port Iwo Jima, Guadalcanal and Coral Sea; those additional conversions are not completed by this change.

## Findings

The actual installed Wake minimap texture is the filled 1024 × 1024 image, with the island, carriers and surrounding sea visible. The installed WW2 MinimapCombatAreaDetail texture is white DXT5 with alpha zero at every pixel; stock mp_common's is black with alpha 255. The old transparent-texture approach was already installed and cannot by itself account for disabling the observed engine overlay.

Native inspection identifies a separate static-map draw pass using `Systems/UI/Shaders/CombatAreaShader`. Function 0x921420 obtains that shader and stores the compiled rendering state at renderer+0x264C4. In 0x921680, the base map is drawn first; the following pass binds that shader at 0x921E01 and submits a second quad. It has independent renderer state. The code identifies an overlay distinct from the underlying map image; it does not establish full-frame appearance without an in-game check.

## Change

`src/dll/gamemode.cpp` installs a guarded mid-function hook at 0x921CF7. In Pacific War mode it resumes at 0x921E29, after the combat-area overlay submission. In other modes it runs the displaced instruction through the normal trampoline and executes the original pass.

The hook verifies the displaced instruction, shader-binding instruction and continuation bytes before installation; unexpected bytes leave that renderer path unchanged. The bridge saves/restores GPRs, stack, EFLAGS, x87 state, MXCSR and XMM registers around the Pacific predicate. It participates in OPFOR's existing startup patch batch.

The map's image, objectives, combat-area entities and geometry, out-of-bounds timing, and playable bounds are unchanged. No BF1943 source files, map bundles or shader databases were changed. This is a runtime Pacific-mode policy, so newly converted Pacific maps inherit it through their normal mode registration. The `wake_ui.py` comments now distinguish its transparent detail texture from this engine-pass bypass.

## Verification and install

- Full build succeeded without compiler warnings/errors; the normal build installed the DLL into the OPFOR game copy.
- Existing native tests: 565 checks across 11 suites, zero failures/warnings.
- Tool tests: 169 passed, zero failed, six slow tests skipped.
- Extracted the actual compiled bridge from `build/gamemode.obj`, relocated it into a standalone 32-bit Windows harness, and executed 128 alternating Pacific/stock paths. A deliberately clobbering predicate changed SIMD, x87, MXCSR and flags. Both destinations and preservation of all tested machine state passed.
- Verified that this compiled bridge occurs exactly once in the installed DLL and that installed DLL bytes match the build output.
- Installed DLL SHA256: `330e85602af9b93c9e220df056312a7e6aac733058a58bd31f8e434c50185a44`.
- Original DLL backup: `work/ww2/map-visibility-20261112/before-dinput8.dll`.

Artifacts under `work/ww2/map-visibility-20261112`: installed asset snapshots, `map.png`, native pseudocode, `build.log`, native/tool test logs, `compiled-detour.json`, `bridge_test.cpp`, extraction/verification scripts and `verification.json`. The harness can be regenerated using `extract_detour.py` after a native build and run using `test_bridge.bat` in that directory.

## Runtime confirmation still required

Inspect both the loading-screen and pause-menu maps in Pacific War. Check visibility of the full surrounding sea and both carriers, objective icons, map pan/zoom and gameplay bounds. Compare a stock BFBC2/Vietnam map to confirm its original shading remains. No visual playtest was performed during this change, and no claim of observed on-screen resolution is made.

## Evidence folder removed 2026-11-13

`work/ww2/map-visibility-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
