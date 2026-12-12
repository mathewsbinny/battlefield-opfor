---
title: The BFBC2 engine
type: readme
audience: developer
status: current
owner: engine
last-reviewed: 2026-12-11
---
# The BFBC2 engine

These pages explain the BFBC2 PC engine (Frostbite 1.5, `BFBC2Game.exe` build 795745, image base 0x00400000, no RTTI
or PDB) as bfo uses it. Addresses are for that build; each page cites the suite's spec rules, which hold the evidence
and its grade.

## Eras, menus and the front end
| Page | What it explains | Spec chapters |
|---|---|---|
| [Eras and game modes](eras-and-game-modes.md) | mode ids, the engine's era value, the native-era table, playable eras | `engine/gamemodes.md`, `engine/eras.md`, `engine/eras_n.md`, `engine/levels.md` |
| [Menus and APT](menus-and-apt.md) | APT movies, the menu patches, the controller map, the console menu conversion | `engine/menus.md`, `formats/apt.md`, `engine/hud.md`, `engine/loading.md` |
| [UI 3D scenes](ui-3d-scenes.md) | the Gunrack and BFBC1's 3D minimap | `engine/hud.md`, `engine/menus.md` |
| [Persistence](persistence.md) | stats, unlocks, settings, saves, the per-game folders | `engine/persistence.md`, `engine/settings.md` |
| [Offline network](offline-network.md) | the in-process host, the offline menus, the network guard | `engine/network.md`, `engine/network_feasibility.md`, `engine/loading.md` |
| [Input](../../../engine/input.md) | devices, prompts, the pad bridge, aim assist | `engine/input.md`, `engine/soldier.md` |

## Data and loading
| Page | What it explains | Spec chapters |
|---|---|---|
| [Bundles and level registration](bundles-and-registration.md) | bundle stacks, `package.mft`, `bundleManifest`, the VFS router | `model/bundles.md`, `model/registration.md`, `formats/fbrb.md`, `engine/streaming.md` |
| [Physics materials](materials-and-physics.md) | the material slots for damage, penetration and effects | `engine/materials.md`, `formats/havok.md`, `formats/collision.md` |

## AI, rendering and sound
| Page | What it explains | Spec chapters |
|---|---|---|
| [Bots](../../../engine/bots.md) | bfo's own bots: behaviour per game and mode, host integration | nemesis's behaviour spec |
| [DICE AI and path data](dice-ai.md) | DICE's AI, Kynapse path data, the stock-multiplayer bot layer | `engine/ai.md`, `engine/bot_ai.md`, `engine/kynapse_runtime.md`, `model/ai_orders.md`, `formats/hpd.md`, `formats/kynapse.md` |
| [Rendering and shaders](rendering-and-shaders.md) | the renderer, translated shaders, the graphics API | `engine/rendering.md`, `engine/lighting.md`, `engine/weather.md`, `formats/shaderdb.md`, `transforms/shaders.md` |
| [Rendering of ported content](../../../engine/rendering-ported-content.md) | defects found on ported levels and their fixes | `transforms/shaders.md` |
| [Audio](audio.md) | sound formats, the two sound crashes, voice-over, conversion | `engine/audio.md`, `engine/sound_graph.md`, `formats/audio.md` |

## The host
| Page | What it explains | Spec chapters |
|---|---|---|
| [Host patching](../../../engine/host-patching/README.md) | every patch site of the engine host, per module | `engine/module.md`, `engine/patch_sites/*.toml`, `engine/crashes.md` |

Spec chapters are under `<suite>/spec/`. Coverage by system is `<suite>/spec/COVERAGE.md`; terms are in
`<suite>/spec/glossary.md`.

## Topics without a page
Gameplay (modes, spawns), weapons, vehicles, destruction, terrain and water, vegetation, animation, the campaign, text
and localisation, and the crash index have no page yet. The spec chapters in `<suite>/spec/engine/` are the
reference for them.
