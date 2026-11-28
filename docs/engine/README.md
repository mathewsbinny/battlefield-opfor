# The BFBC2 engine: topic articles

Articles of current truth about the BFBC2 PC engine (Frostbite 1.5, `BFBC2Game.exe` build 795745, image base
0x00400000, no RTTI or PDB) as battlefield-opfor uses it. Addresses are for that build. Each article links the
suite's specification rules as its sources; the rules hold the evidence and the grades.

Almost all of this is **static only**: read from the executable or the data. In-game tests have been paused since
2026-11-20.

| Article | Status | Spec chapters |
|---|---|---|
| [eras-and-game-modes.md](eras-and-game-modes.md) | **written** | `engine/gamemodes.md`, `engine/eras.md`, `engine/eras_n.md`, `engine/levels.md` |
| [menus-apt.md](menus-apt.md) | **written** | `engine/menus.md`, `formats/apt.md`, `engine/hud.md`, `engine/loading.md` |
| [ui-3d-scenes.md](ui-3d-scenes.md) | **written** | (no chapter yet; XB3D0's findings) |
| [persistence.md](persistence.md) | **written** | `engine/persistence.md`, `engine/settings.md` |
| [network-offline.md](network-offline.md) | **written** | `engine/network.md`, `engine/network_feasibility.md`, `engine/loading.md` |
| [input.md](input.md) | **written** | `engine/input.md`, `engine/soldier.md` |
| [bundles-registration.md](bundles-registration.md) | **written** | `model/bundles.md`, `model/registration.md`, `formats/fbrb.md`, `engine/streaming.md` |
| [ai-navkit.md](ai-navkit.md) | **stub** | `engine/ai.md`, `engine/bot_ai.md`, `engine/kynapse_runtime.md`, `model/ai_orders.md`, `formats/hpd.md`, `formats/kynapse.md` |
| [rendering-shaders.md](rendering-shaders.md) | **stub** | `engine/rendering.md`, `engine/lighting.md`, `formats/shaderdb.md`, `transforms/shaders.md` |
| [audio.md](audio.md) | **stub** | `engine/audio.md`, `engine/sound_graph.md`, `formats/audio.md` |
| [host-patching.md](host-patching.md) and [host-patching/](host-patching/README.md) | **written** (HK0) | `engine/module.md` (MOD-SITE-*, `engine/patch_sites/*.toml`), `engine/crashes.md`, `engine/internals.md` |

## The specification's chapters
The specification has four layers (see [../goals/specification.md](../goals/specification.md)):
- **Formats** (`<suite>/spec/formats/`): aimanim, animtree, apt, audio, bf1943, bigf, bink, collision, culltree, dbx,
  fbrb, game_folder, granny, havok, hpd, kynapse, loc, mesh, navsample, occluder, res, shaderdb, soot, stfs, terrain,
  texture, water, xiso, xmlinst.
- **Model** (`<suite>/spec/model/`): types, references, bundles, level, registration, ai_orders.
- **Engine** (`<suite>/spec/engine/`): ai, animation, audio, bot_ai, campaign, crashes (an index of fault addresses),
  data_classes, decals, destruction, effects, eras, eras_n, gamemodes, gameplay, hud, input, internals,
  kynapse_runtime, levels, lighting, loading, materials, menus, module (the OPFOR patch points), network,
  network_feasibility, onslaught, persistence, rendering, scripting, settings, soldier, sound_graph, squads,
  streaming, text, vegetation, vehicles, weapons, weather, typeinfo/.
- **Transforms** (`<suite>/spec/transforms/`): console, culltree, dbx, dependencies, export, install,
  kynapse_generation, navkit, pack, projectlog, shaders, stockmp, terrain_edit, terrain_gen, validation, ww2.

Coverage by system: `<suite>/spec/COVERAGE.md`. Everything in DICE's files and the rules that cover it:
`<suite>/spec/CENSUS.md`. Terms: `<suite>/spec/glossary.md`.

## Topics not yet given an article
Gameplay (modes, Conquest, Rush, spawns), weapons, vehicles, materials and destruction, terrain and water,
vegetation, weather and lighting, animation, campaign, text and localisation, settings. A later KB round can add
them; until then the spec chapters above are the reference.
