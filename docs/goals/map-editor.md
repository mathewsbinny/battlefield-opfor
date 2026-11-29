# Goal: the map editor and authoring

**Status:** written; checked 2026-11-28 (KB1). The editor (`bfbc2-editor.exe`, Rust, egui on wgpu) edits existing maps, exports them to any era and
mode, has gameplay tools (E4), terrain sculpt and paint (E5), Create Level from a height map or the terrain generator
(E7 with TG1 to TG4), and a game-accurate Direct3D 11 view. **Queued:** E6 vegetation, the RenderDoc lighting work,
the authoring block AUT0 to AUT7, classic maps CM0, the road tool RD1, the weather editor VW3. The first in-game test
of an exported level is **on hold**.

## The Asset Viewer, the level inspector and the new name (2026-11-28)
- **Sandtable:** the editor is being renamed Sandtable; its build-and-install pipeline (SANDTABLE-SHIP) is planned.
  Names in this knowledge base stay `bfbc2-editor.exe` until the rename lands.
- **Asset Viewer (AV-CORE, AV-P17, AV-P18; suite branches, not merged):** one audit and modding viewer inside the
  editor's asset browser. AV-CORE: the core and panels P1 (geometry, LODs, vertex layouts, strides against DICE's rule)
  and P2 (textures by channel, normal maps as the game reads them, mips), a compare mode against a DICE twin or Xbox
  source, a headless `bfbc2 assetview`; 120 stock DICE meshes and their textures pass its checks. AV-P17: a read-only
  APT movie viewer (`bfbc2 aptview`). AV-P18: the level and bundle inspector, `bfbc2 levelcheck`, which checks a level's
  registration, bundles, references, classes the PC game lacks, shader databases, path data, AI flags and minimap, and
  names the crash sites the host guards. Panels P3-P16 are queued (ASSET-VIEWER).
- **Why it exists:** the conversion audit AUD-CV1 found its checks had no tools. Of 985 converted items, 541 are
  defect-found, 268 unchecked, 82 not applicable, 9 need a viewer panel, 85 proven correct; AUD-FIX1 fixed one root cause
  (BFBC1 vertex strides, UG-LAYOUT) and the audit's BC1-DICE finding is in [../eras/bfbc1.md](../eras/bfbc1.md).

## What
- Grown from the suite's Map Inspector, not a new app (2026-11-16). First edits existing maps, later new maps from
  imported or generated terrain populated with the games' assets.
- For public modders too: a guided GUI with validation. An explicit WW2 mode (no modern kits on WW2 maps).
- Edited stock maps never overwrite the original: always a new name. Projects are small, data-driven and shareable
  without any EA content until built.
- A terrain generator of our own from the game's assets (2026-11-23).
- Classic BF1942 / BF Vietnam maps rebuilt by hand with BFBC2 and BF1943 assets only, never Refractor assets
  (2026-11-23; feasibility round first, end of the queue, awaits the user's go-ahead).
- Authoring scope (2026-11-27): level logic, minimap and loading pictures, destruction on new models, prefabs, text
  strings, server presets are authored; vehicles, weapons, kits, effects, materials, sound and animation are only
  chosen between the games' versions and modified; single-player missions and cutscenes are out of scope.
- A shared design language across the suite's GUIs (2026-11-16).

The user's rulings in full: [../decisions/map-editor.md](../decisions/map-editor.md). The plans not built yet (the UX
draft's remainder, stage 2 and 3, the AI workspaces): [../plans/map-editor.md](../plans/map-editor.md). The
terrain generator's round plan: [../plans/terrain-generator.md](../plans/terrain-generator.md).

## Sources
- Round results of 2026-11-28, by round name: AV-CORE, AV-P17, AV-P18, AUD-CV1, AUD-FIX1.
- [../decisions/map-editor.md](../decisions/map-editor.md) and [../plans/map-editor.md](../plans/map-editor.md) (moved from the suite's
  editor record in KB2, 2026-11-28).
- `<suite>/bfbc2-map-editor/EDITOR_ARCHITECTURE.md` (the design as built), `<suite>/ROADMAP.md` (the editor's Done rows and AUT, CM, RD1,
  VW rows).
- `<suite>/spec/transforms/export.md` (XEXP-*), `validation.md` (XVAL-*), `terrain_edit.md` (TEDIT-*),
  `terrain_gen.md` (TGEN-*), `projectlog.md` (XLOG-*).
