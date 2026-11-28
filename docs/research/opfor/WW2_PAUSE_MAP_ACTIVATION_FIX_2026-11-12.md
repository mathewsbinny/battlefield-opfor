# Pause-map blackout: direct-launch activation fix — 2026-11-12

> **KB1 (2026-11-28):** current for OPFOR's module (the level's map context gates the skip). battlefield-opfor's host gates it on the session era instead, a known issue in its patch-site record. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [../../engine/host-patching/era-menus.md](../../engine/host-patching/era-menus.md).

> Origin: project-opfor-bfbc2 `research/WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The user accepted the Option B sky in-game but reported that the pause minimap remains blacked out. The accepted sky packages are untouched by this fix.

## Confirmed cause

Read-only inspection of the running BFBC2 process (PID 27780) found:

- The overlay hook at 0x921CF7 is installed and jumps to OPFOR's compiled detour.
- The installed and Pacific flags read true in its predicate.
- UiManager at 0x1CA89D80 reports engine menu mode 0 at offset 0xC8C8C.
- The predicate requires engine mode 1, so it returns false in this direct Wake playtest. The render bypass therefore never activates despite the hook's successful installation message.

`live-ui.json` and `read_live.py` record the bytes, pointers and predicate instructions. No writes were made to the running process.

## Correction

The existing level-start notification path now records a map context in gamemode.cpp: Unknown, Stock or Pacific. This includes the start-request queue, dev/local starts and named matchmaking requests through the existing PersistenceLevelStarted routing.

The renderer's policy follows a known level first. A known Pacific level bypasses combat-area map shading even if engine menu mode is 0; a known stock/Vietnam level retains stock shading even if a Pacific menu flag remains set. Only an unknown level/menu preview falls back to PacificActive(). Matchmaking "any" clears the named context to that fallback.

Context is atomic and read without level lookup or locking in the rendering path. One activation log is emitted when suppression first runs. The underlying byte-guarded overlay hook and its machine-state preservation are unchanged. Gameplay combat areas, out-of-bounds rules, objectives, map imagery and sky assets are unchanged.

## Verification and status

- Staged native DLL build succeeded; no copy into the running game was attempted.
- 575 native checks across 11 suites, zero failures/warnings, including direct launches in engine modes 0/1, explicit stock-map override and context transitions.
- 184 tool tests passed, zero failed; six slow checks skipped.
- 128 actual compiled-detour branch/state-preservation checks passed.
- Candidate: `work/ww2/pause-map-mask-20261112/candidate-dinput8.dll`, SHA256 `51b46967c1f0a57a9db07573589665738d949ca6c00edc7ca0697452ef41926f`.
- After the user exited, the candidate was installed and Wake was relaunched. The installed DLL hash matches the staged/tested candidate. All recorded Wake/sky package hashes remain unchanged.
- The minimap's final visual result still needs a playtest after restart; the live inspection establishes the missed activation condition, not a screenshot of the corrected output.

`verification.json` records the accepted Wake package hashes, stage status and counts. The before-DLL/source snapshots and full test logs are retained in the same artifact directory.

## Restart confirmation

Wake reached session state 3 at +37.1 seconds. Runtime logs now show the level context `Levels/WAKE_ISLAND_S -> hide combat-area shading` followed by `combat-area overlay bypass active (WW2 level)`. This confirms the formerly inactive bypass now executes. Visual confirmation of the final pause-map appearance remains with the user; no screenshot was obtained. The game is left open.

## Evidence folder removed 2026-11-13

`work/ww2/pause-map-mask-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
