# Wake pause-map edge sampling repair - 2026-11-12

> **KB1 (2026-11-28):** current: the ocean extension works since 2026-11-13 (its final section). 0x921CDB and 0x921420 rechecked against DC0 and the patch-site table on 2026-11-28; battlefield-opfor's host carries the same hook ([../../engine/host-patching/era-menus.md](../../engine/host-patching/era-menus.md)). Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_PAUSE_MAP_EDGES_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The user confirmed that distortion was confined to the outer edges/corners;
island and carrier coordinates remained correct after the combat-area overlay
bypass. The base-map UI Texture shader samples with clamped addressing. Drawing
past its 0..1 UV square therefore repeats edge texels, producing streaks in the
newly exposed corners. This is separate from the removed combat-area blackout.

## Implementation

- New `minimap_edges.py` adds `Systems/UI/Shaders/PacificMinimap_Wake` to the
  DX9/10/11 core UI shader databases. It preserves the native vertex shaders,
  render states, bindings, tint, alpha and fade calculations.
- In-bounds UV samples retain the native map exactly. Outside, the shader blends
  over 12 texels into a repeated, land-free 200px sea tile from the existing
  minimap (x=525, y=75). The original 25px grid phase is preserved. This is a
  cosmetic ocean continuation, not additional geographic source data.
- A signature-checked hook at 0x921CDB selects the new state on the first map
  quad for `Levels/WAKE_ISLAND_S` only. The existing second-pass blackout bypass
  remains. No world-to-map transform, icon positions, combat area or buoy
  placement changes. Unknown, stock, and other Pacific maps do not select it.
- State creation follows the native UI resource lookup and renderer factory
  from 0x921420, with the native program addRef/release sequence. State caching
  is keyed to the UI renderer and shader manager; the callback runs on the UI
  draw thread. A missing shader retains the native image and reports the issue.
- `rebuild_all.py` produces the entry, and `wake_install.build_shared()` includes
  it. Install staging rebases the new entry onto the currently installed UI
  databases, retaining unrelated entries added since the producer last ran.

## Verification

- Native-vs-new WARP rendering: 2,048 sampled pixels; the 1,024 in-bounds pixels
  match exactly (maximum RGBA error 0). The out-of-bounds corner fixture has
  genuine varying detail where native clamp produces a constant pixel.
- All DX9/10/11 databases parse and pass consistency checks, retain all 19
  existing programs, and produce byte-identical output on a second patch.
- Compiled 41-byte detour: 128 execution checks preserve GPRs, stack, EFLAGS,
  x87, MXCSR and XMM0-7; the helper receives the correct packet/minimap arguments.
- Native regression suites: 583 checks, no failures or compiler warnings.
- Python regression suite: 184 passed, 6 slow tests skipped; the newly added
  cross-backend preservation/idempotence regression also passes separately.
- Staged startup bundle changes only three shader database entries; 260 other
  entries and all entry names/types/flags are preserved.

## Installed state

Installed into `project-opfor-bfbc2/game` while the game was closed. Backups and
verification artifacts are under `work/ww2/minimap-edge-20261112`; startup also
has `.opfor-minimap-edges-orig` and standard stage bookkeeping.

- DLL SHA256: `a0488da76025587ad13974f9de1f694de0bc5677c5524a4d7a862503b0d12cb5`
- startup SHA256: `c8b06e0ceada00e012dc3396f097391fe0605fffbb08017da17e345c3dd4d3a0`
- Wake level/terrain/ingame/loader bundles are byte-identical to the accepted
  Option B installation. Their hashes are in `installed-verification.json`.

Visual confirmation of native shader activation and appearance remains pending
in the next in-game pause-map playtest. No runtime visual success is claimed by
the offline render checks. Successful first use logs
`Pacific map: Wake ocean extension shader active`.

## Update 2026-11-13: off by default

In the 2026-11-13 playtest the corner minimap, the pause map and the deploy map
were fully transparent on the WW2 levels. Both Pacific map hooks were put behind
`opfor.ini` switches (`[debug] map_ocean`, `map_overlay_bypass`, re-read at every
level start); with `map_ocean=0` alone the maps are solid again (user-confirmed).
The ocean extension is therefore off by default (`map_ocean` defaults to 0 in
gamemode.cpp); the combat-area bypass stays on.

## Cause and fix 2026-11-13

A RenderDoc capture of the HUD with the ocean on and one with it off settled it:
the map pass is **not** the stock Texture shader, as assumed above. The corner
minimap's draw uses `Systems/UI/Shaders/AlphaTexture`: the map image (1024 x 1024)
at t0 sampled at `uv.xy` with clamped edges, the 64 x 64 alpha map that shapes the
map at t1 sampled at `uv.zw`, alpha = alpha map x colour alpha x (1 - fade). The
entry here was a Texture clone (other inputs, one texture), and with its state on
the packet the game skipped the draw entirely: the draw is missing from the
ocean-on frame, hence the transparent maps. The same clamped sampling is the
stretched edges seen with the ocean off.

`minimap_edges.py` now clones AlphaTexture and writes its pixel shader with
AlphaTexture's names, registers and inputs (Dx9 `sampler_textureMap` s0 /
`sampler_alphaMap` s1; Dx10 / 11 `texture_textureMap` t0, `texture_alphaMap` t1,
`sampler0` s0; TEXCOORD0 colour, TEXCOORD1 uv, TEXCOORD2 fade), with the sea tile
past the image edge as before. Checked in game (unattended, Wake): the deploy map,
the corner minimap and the pause map draw solid, the minimap with the same
opacity as with the ocean off, and the sea continues past the image edge with no
stretched texels (a faint line where the 12-texel blend meets the image).
`map_ocean` defaults to 1 again. test_ww2_minimap_edges checks the AlphaTexture
interface on all three backends.

## Evidence folder removed 2026-11-13

`work/ww2/minimap-edge-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
