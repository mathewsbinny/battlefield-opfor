# UI 3D scenes (the Gunrack and the 3D minimap)

**Status:** **written**, **static only** (XB3D0, 2026-11-27); checked 2026-11-28 (KB1). No spec chapter covers this
yet; a spec rule family is a suggested follow-up. The rounds GRK0-GRK4 and MMAP0-MMAP2 are **queued** (renamed on
2026-11-27 from GR / MM, whose codes clashed with suite rounds; see [../plans/README.md](../../../plans/README.md)), and
HK0 planned the host side as HK4 (the scene glue: 0xFA8D80, 0xFA4BF0, 0xFA4550, 0xFA7EB0), to run with the GRK
rounds. The addresses here were rechecked against DC0 on 2026-11-28; each is a function start.

## Current truth
- **The PC engine still contains the console's UI 3D scene system, fully compiled.** It loads a `Scene.SceneData`,
  spawns its objects into a private world, renders it through a camera view, and publishes the result as a named
  texture that APT movies draw.
- **Loading:** `owner.loadScene` (0xFA8D80) builds a scene object (0x120 bytes, with a 0x8F10-byte world) and calls
  the loader 0xFA8390, which loads the partition, its `<name>/Shaders` and its objects. `scene.createView` is
  0xFA4550.
- **Binding to a texture:** an orphaned console bind body (0xFA4BF0, no callers on PC) creates a view
  (field of view pi/4, far 1000, near 0.05) and inserts its render texture under the scene's name into the
  named-texture map, the same map `loadTexture` fills.
- **What is missing on PC is only the movie glue:** the menu callback's cases for `load3D`, `bind3D`, `pop3D` and
  `unload3D` just return. So the Gunrack showroom draws nothing.
- **Proof that the path runs:** the HUD minimap's initialisation (0x9330C0) uses it. With no `/UI/minimap/Texture`
  it picks `<level>/ui/minimap/minimap_final` (else `minimap_raw`), loads the scene and creates a view named
  "minimap". That is BFBC1's 3D minimap, the HUD minimap's mode 1, unused since BFBC1.

## The Gunrack (BFBC1's weapon showroom)
- BFBC1's Xbox main menu holds 40 scenes `Scenes/UI/Gunrack/<W>_ui`: an outdoor light and a reference to the weapon
  object, field of view 60, near 0.05, far 10000, and its own Xbox shader database.
- Each weapon is an animated mesh on the shared `ske01` skeleton with a Granny animation. In total 40 skinned mesh
  sets, 41 meshes, 40 animations, 73+ textures and a UI camera mesh.
- The movie side (`dice.SceneManager`): `push` sends `load3D` then `bind3D` and draws the named texture; `pop` sends
  `pop3D`; `destroy` sends `unload3D`; the showroom sends `setGunrackWeapon`, reads a row from
  `extern.currentGunrackWeapon` and sends `zoomGunrackCamera`; the right stick rotates the weapon.
- battlefield-opfor's port today copies another level's shader databases as donors and leaves the meshes in Xbox
  format (CA0: 0 of 41 Gunrack mesh sets have an entry). That breaks the conversion-depth rule and draws nothing.
  SC1 (**issued**, xenolith's `bfo-shaders` / `sc1` branch, 2026-11-28) is building PC shader databases for ported
  Xbox content, with a `gunrack-shaders` command.

**Recommended design:** the engine's own renderer. The host answers `load3D` / `bind3D` / `pop3D` / `unload3D` with
the engine's own scene functions, and rotation and zoom write the view's camera matrix. The meshes, animations,
textures and per-scene shaders need a true conversion. Fallbacks: a host D3D11 renderer, or a hidden front-end level
(not recommended).

## BFBC1's 3D minimap
Per level, `UI/minimap/minimap_final` is a scene with a 5 x 5 grid of meshes, a spline model, a combat-area mesh, a
light and its own shaders, with a cheaper `minimap_raw` and shared scene settings. The design is to use the engine's
mode 1: ship the scenes converted and no minimap texture, then verify the draw, update and zoom. Last resort: a baked
2D texture. Risk: mode 1 has been unused since BFBC1. MMAP1 is the cheaper first proof of the scene path.

Today (bfo-fix3, c85202f, CA0 #15) BFBC1's level descriptions point `MinimapTexture` at each level's own
`minimapTexture`, as their level-00 copies do (before, they named a 3D scene). Whether that texture is what keeps the
HUD off mode 1 is for MMAP0 to check (**to confirm**).

## Live runs needed
One scene's texture appears; all 40 cycled 10 times while memory and handles are watched; Dx9, 10 and 11; reference
captures from the BFBC1 recompilation.

## Sources
- [XB3D0 report](../../../research/rounds/XB3D0_REPORT_2026-11-27.md) sections A, B, E (2026-11-27).
- [CA0 report](../../../research/rounds/CA0_REPORT_2026-11-27.md) shader rank 1 and 6.
- [XBM0 report](../../../research/rounds/XBM0_REPORT_2026-11-27.md) 1.1 (the Gunrack inventory).
- The ruling of 2026-11-27 that the Gunrack and 3D minimap are implemented, not dropped
  ([../decisions/README.md](../../../decisions/README.md)).
- Related spec: `<suite>/spec/engine/hud.md` (the minimap), `<suite>/spec/engine/menus.md` (the callback),
  `<suite>/spec/formats/granny.md`, `<suite>/spec/formats/mesh.md`.
