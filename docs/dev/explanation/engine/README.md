# The BFBC2 engine: topic articles

Articles of current truth about the BFBC2 PC engine (Frostbite 1.5, `BFBC2Game.exe` build 795745, image base
0x00400000, no RTTI or PDB) as battlefield-opfor uses it. Addresses are for that build. Each article links the
suite's specification rules as its sources; the rules hold the evidence and the grades.

Almost all of this is **static only**: read from the executable or the data. In-game tests have been paused since
2026-11-20.

Every article was checked against the code, DC0's database and the later rounds in KB1 (2026-11-28).

### Eras, menus and the front end
| Article | Status | Spec chapters |
|---|---|---|
| [eras-and-game-modes.md](eras-and-game-modes.md) | **written** | `engine/gamemodes.md`, `engine/eras.md`, `engine/eras_n.md`, `engine/levels.md` |
| [menus-apt.md](menus-and-apt.md) | **written** | `engine/menus.md`, `formats/apt.md`, `engine/hud.md`, `engine/loading.md` |
| [ui-3d-scenes.md](ui-3d-scenes.md) | **written** | (no chapter yet; XB3D0's findings) |
| [persistence.md](persistence.md) | **written** (the promotional unlock codes folded in, KB1) | `engine/persistence.md`, `engine/settings.md` |
| [network-offline.md](offline-network.md) | **written** | `engine/network.md`, `engine/network_feasibility.md`, `engine/loading.md` |
| [input.md](../../../engine/input.md) | **written** (the controller and aimer page folded in, KB1) | `engine/input.md`, `engine/soldier.md` |

### Data and loading
| Article | Status | Spec chapters |
|---|---|---|
| [bundles-registration.md](bundles-and-registration.md) | **written** | `model/bundles.md`, `model/registration.md`, `formats/fbrb.md`, `engine/streaming.md` |
| [materials-physics.md](materials-and-physics.md) | **written** (new, KB1) | `engine/materials.md`, `formats/havok.md`, `formats/collision.md` |

### AI, rendering and sound
| Article | Status | Spec chapters |
|---|---|---|
| [bots.md](../../../engine/bots.md) | **written** (2026-12-06): OPFOR's bot spec: rulings, behaviour per era and mode, host integration, status | (Nemesis's `BEHAVIOUR_SPEC.md`) |
| [ai-navkit.md](dice-ai.md) | **written** (KB1; the stock-MP AI page folded in) | `engine/ai.md`, `engine/bot_ai.md`, `engine/kynapse_runtime.md`, `model/ai_orders.md`, `formats/hpd.md`, `formats/kynapse.md`, `transforms/navkit.md`, `transforms/kynapse_generation.md` |
| [rendering-shaders.md](rendering-and-shaders.md) | **written** (KB1) | `engine/rendering.md`, `engine/lighting.md`, `engine/weather.md`, `engine/crashes.md`, `formats/shaderdb.md`, `transforms/shaders.md` |
| [rendering-ported-content.md](../../../engine/rendering-ported-content.md) | **written** (new, KB1): the Wake defect ledger, classes C1-C13 | `transforms/shaders.md` |
| [audio.md](audio.md) | **written** (KB1) | `engine/audio.md`, `engine/sound_graph.md`, `formats/audio.md`, `transforms/console.md` |

### The host
| Article | Status | Spec chapters |
|---|---|---|
| [host-patching.md](../../../engine/host-patching.md) and [host-patching/](../../../engine/host-patching/README.md) | **written** (HK0); HK1 and bfo-fix4 are changing sites (2026-11-28) | `engine/module.md` (MOD-SITE-*), `engine/patch_sites/*.toml` (on the suite's `hk0` branch only, not yet on its main), `engine/crashes.md`, `engine/internals.md` |

## The specification's chapters
The specification has four layers (see [../goals/specification.md](../../../goals/specification.md)):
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
Gameplay (modes, Conquest, Rush, spawns), weapons, vehicles, destruction, terrain and water,
vegetation, animation, campaign, text and localisation, settings (weather and lighting are covered as far as the
renderer needs them in [rendering-shaders.md](rendering-and-shaders.md)), and the crash index. A later KB round can add
them; until then the spec chapters above are the reference.
