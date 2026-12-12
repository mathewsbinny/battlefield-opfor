---
title: UI 3D scenes
type: explanation
audience: developer
status: current
owner: menus
last-reviewed: 2026-12-11
---
# UI 3D scenes

This page explains the engine's UI 3D scene system, which draws a small 3D world into a texture that a menu or HUD
movie shows, and how bfo uses it for BFBC1's Gunrack weapon showroom and its 3D minimap. Read it before you touch
`ui_3d_scene.rs` or the Gunrack conversion.

## The problem
BFBC1's Xbox menus show each weapon in a rotating 3D showroom (the Gunrack), and its HUD draws a 3D minimap. The PC
engine still contains the scene system both need, fully compiled, but the menu commands that drive it do nothing on
PC, and the scenes' meshes and shaders are in Xbox format.

## How it works

### The scene system
- It loads a `Scene.SceneData`, spawns its objects into a private world, renders it through a camera view, and
  publishes the result as a named texture that APT movies draw.
- **Loading:** `loadScene` (0xFA8D80) builds a scene object (0x120 bytes, with a 0x8F10-byte world) and calls the
  loader 0xFA8390, which loads the partition, its `<name>/Shaders` and its objects. `createView` is 0xFA4550.
- **Binding to a texture:** a console bind body (0xFA4BF0, no callers on PC) creates a view (field of view pi/4, far
  1000, near 0.05) and inserts its render texture under the scene's name into the named-texture map, the same map
  `loadTexture` fills.
- **What PC lacks is the movie glue:** the menu callback's cases for `load3D`, `bind3D`, `pop3D` and `unload3D` just
  return.
- **Proof that the path runs on PC:** the HUD minimap's initialisation (0x9330C0) uses it. With no
  `/UI/minimap/Texture` it picks `<level>/ui/minimap/minimap_final` (else `minimap_raw`), loads the scene and
  creates a view named "minimap". That is the HUD minimap's mode 1, unused in BFBC2.

### The Gunrack
- BFBC1's Xbox main menu holds 40 scenes, `Scenes/UI/Gunrack/<weapon>_ui`: an outdoor light and a reference to the
  weapon object, field of view 60, near 0.05, far 10000, and its own shader database.
- Each weapon is an animated mesh on the shared `ske01` skeleton with a Granny animation.
- The movie side (`dice.SceneManager`): `push` sends `load3D` then `bind3D` and draws the named texture; `pop` sends
  `pop3D`; `destroy` sends `unload3D`. The showroom sends `setGunrackWeapon`, reads a row from
  `extern.currentGunrackWeapon` and sends `zoomGunrackCamera`; the right stick rotates the weapon.
- The host answers those commands with the engine's own scene functions (`crates/opfor-host/src/ui_3d_scene.rs`,
  hooks at 0xFA8D80, 0xFA4BF0, 0xFA4550 and 0xFA7EB0, each checked against its expected prologue). Rotation and
  zoom write the view's camera matrix. It is active in the BFBC1 era only.
- Setup converts the scenes' meshes, animations and textures and builds each scene's own Dx9, Dx10 and Dx11 shader
  databases (`xenolith gunrack-shaders`, run by `opfor-cli bfbc1-mainmenu`; see
  [shader databases](../shader-databases.md)).

### BFBC1's 3D minimap
- Per level, `UI/minimap/minimap_final` is a scene with a 5 x 5 grid of meshes, a spline model, a combat-area mesh,
  a light and its own shaders, with a cheaper `minimap_raw`.
- bfo uses the engine's mode 1: it ships the scenes converted, and the HUD loads the scene in a match.
- **The view-setup fix.** BFBC2 loads UI scenes only in its menus. When BFBC1's HUD loads its minimap as the first UI
  scene in a match, the scene's UI preset reaches the main view's settings, and the main view loses its static-entity
  budget; the static cull merge then writes past an empty buffer. The host's view-setup detour puts the world's
  static-entity count back whenever it finds the preset in a match; menus keep the engine's behaviour.

## Design choices
- **The engine's own renderer.** The scenes draw through DICE's scene code, so lighting, animation and shaders behave
  as the engine intends. The rejected fallbacks were a host Direct3D 11 renderer and a hidden front-end level.
- **A true conversion.** Each scene gets converted meshes and its own translated shaders; copying another level's
  databases draws nothing, because no entry names the Gunrack meshes.

## Limits
- Mode 1 of the HUD minimap was unused in BFBC2, so any engine path it reaches beyond the view setup is untested on
  PC outside BFBC1's levels.
- No spec chapter covers the scene system yet; the facts here are **static only** unless the code says otherwise.

## See also
- Spec: `<suite>/spec/engine/hud.md` (the minimap), `<suite>/spec/engine/menus.md` (the callback),
  `<suite>/spec/formats/granny.md`, `<suite>/spec/formats/mesh.md`.
- Code: `crates/opfor-host/src/ui_3d_scene.rs`, `crates/opfor-cli/src/games/bfbc1/bfbc1.rs`.
- [Menus and APT](menus-and-apt.md).
