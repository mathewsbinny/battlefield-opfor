# Goal: the map editor and authoring

**Status:** written; checked 2026-11-28 (KB1). The editor (`bfbc2-editor.exe`, Rust, egui on wgpu) edits existing maps, exports them to any era and
mode, has gameplay tools (E4), terrain sculpt and paint (E5), Create Level from a height map or the terrain generator
(E7 with TG1 to TG4), and a game-accurate Direct3D 11 view. **Queued:** E6 vegetation, the RenderDoc lighting work,
the authoring block AUT0 to AUT7, classic maps CM0, the road tool RD1, the weather editor VW3. The first in-game test
of an exported level is **on hold**.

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
- [../decisions/map-editor.md](../decisions/map-editor.md) and [../plans/map-editor.md](../plans/map-editor.md) (moved from the suite's
  editor record in KB2, 2026-11-28).
- `<suite>/bfbc2-map-editor/EDITOR_ARCHITECTURE.md` (the design as built), `<suite>/ROADMAP.md` (the editor's Done rows and AUT, CM, RD1,
  VW rows).
- `<suite>/spec/transforms/export.md` (XEXP-*), `validation.md` (XVAL-*), `terrain_edit.md` (TEDIT-*),
  `terrain_gen.md` (TGEN-*), `projectlog.md` (XLOG-*).
