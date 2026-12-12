---
title: Battlefield OPFOR documentation
type: readme
audience: player, developer
status: current
owner: docs
last-reviewed: 2026-12-11
---
# Battlefield OPFOR documentation

This is the home of battlefield-opfor's documentation. Players start under "Play"; developers start under
"Develop" with the build tutorial.

## Play

| Page | What |
|---|---|
| [Get started](user/tutorials/getting-started.md) | install Battlefield OPFOR from your own game files and play your first match |
| [Add a game](user/how-to/add-a-game.md) | add BFBC1, BF1943 or Onslaught to an install you already have |
| [Use a controller](user/how-to/use-a-controller.md) | pads, button prompts and look speed |
| [Choose a graphics API](user/how-to/choose-a-graphics-api.md) | Dx9, Dx10 or Dx11 for a game |
| [Move saves and settings](user/how-to/move-saves-and-settings.md) | where your progress is kept, and how to move it |
| [Repair or uninstall](user/how-to/repair-or-uninstall.md) | fix a damaged install, or remove games or everything |
| [Report a problem](user/how-to/report-a-problem.md) | which logs to attach, and where to send them |
| [Games and eras](user/reference/games-and-eras.md) | the games, their maps and modes |
| [Supported game files](user/reference/supported-game-files.md) | which copies of each game Setup accepts |
| [Config files](user/reference/config-files.md) | the settings in `config\` |
| [Command line](user/reference/command-line.md) | the `opfor-cli` commands a player may need |
| [Install folder](user/reference/install-folder.md) | what each folder of the install holds |
| [Known issues](user/reference/known-issues.md) | current problems and their workarounds |
| [How Battlefield OPFOR works](user/explanation/how-bfo-works.md) | your own game files, your BFBC2 install left alone, offline play |

## Develop

### Tutorials
| Page | What |
|---|---|
| [Build and test](dev/tutorials/build-and-test.md) | from a fresh clone to a passing build, test run and docs check |

### How-to guides
| Page | What |
|---|---|
| [Build against a local xenolith checkout](dev/how-to/build-against-local-xenolith.md) | try uncommitted xenolith changes without committing a patched lock |
| [Re-port an era](dev/how-to/re-port-an-era.md) | re-run one game's port steps in an existing install |
| [Register a new level](dev/how-to/register-a-new-level.md) | the manifest entries a new level needs |
| [Retire a host guard](dev/how-to/retire-a-host-guard.md) | remove a level-fix guard that never fires |
| [Start a level directly](dev/how-to/start-a-level-directly.md) | the `[dev]` start trigger |
| [Run a live bot test](dev/how-to/run-a-live-bot-test.md) | bake navigation data and measure bots in a session |
| [Run the game-data tests](dev/how-to/run-the-game-data-tests.md) | run the tests that need a real install (`BFO_ROOT`) |
| [Write docs](dev/how-to/write-docs.md) | the documentation standard: page types, front matter, style, the checker |

### Reference
| Page | What |
|---|---|
| [Crates](dev/reference/crates.md) | the workspace's crates and the programs they build |
| [opfor-cli commands](dev/reference/cli.md) | every `opfor-cli` command and option |
| [Level reachability](dev/reference/level-reachability.md) | which menu path reaches each level |
| [BF1943 gameplay systems](dev/reference/bf1943-gameplay-systems.md) | air raid, repair stations, landing gear, voice-over, loading screens |
| [BF1943 as shipped](dev/reference/bf1943-as-shipped.md) | the Xbox 360 game the BF1943 port follows |
| [BFBC1 as shipped](dev/reference/bfbc1-as-shipped.md) | the Xbox 360 game the BFBC1 port follows |
| [Bots](dev/reference/bots.md) | the bot specification |
| [Host patches](dev/reference/host-patches/README.md) | every site the engine host patches, per module |

### Explanation
| Page | What |
|---|---|
| [Product scope](dev/explanation/product-scope.md) | what bfo is, what v1 holds, what comes later |
| [Repositories](dev/explanation/repositories.md) | the five repositories and how bfo depends on them |
| [Architecture](dev/explanation/architecture.md) | the hub, Setup, the engine host and the modules |
| [Bot navigation](dev/explanation/bot-navigation.md) | causeway navigation data for the bots |
| [The BFBC2 engine](dev/explanation/engine/README.md) | one page per engine topic: audio, bundles, eras, menus, network, persistence, rendering |
| [Shader databases](dev/explanation/shader-databases.md) | how ported content gets PC shaders |
| [BFBC2](dev/explanation/eras/bfbc2.md), [Vietnam](dev/explanation/eras/vietnam.md), [Onslaught](dev/explanation/eras/onslaught.md) | the eras built on the stock game |
| [BFBC1](dev/explanation/eras/bfbc1.md), [BF1943](dev/explanation/eras/bf1943.md), [all eras](dev/explanation/eras/README.md) | the ported eras |
| [Input](dev/explanation/engine/input.md), [rendering ported content](dev/explanation/engine/rendering-ported-content.md) | pads and aiming per era; how ported content is drawn on the PC engine |

### Decisions
Decision records, one ruling each. A superseded record stays, marked `superseded`.

| Record | Decision |
|---|---|
| [0001](decisions/0001-bfo-builds-its-own-install-from-the-players-files.md) | bfo builds its own install from the player's files and never changes their BFBC2 install |
| [0002](decisions/0002-v1-ships-five-games-together.md) | version 1 ships five games together |
| [0003](decisions/0003-bf1943-plus-is-a-separate-later-era.md) | BF1943 is Vanilla only in v1; BF1943+ becomes its own era later |
| [0004](decisions/0004-each-game-matches-its-original.md) | each game matches its original, except the Xbox 360 menu buttons |
| [0005](decisions/0005-the-hub-may-go-online-the-engine-stays-offline.md) | the hub may go online; the engine host stays offline |
| [0006](decisions/0006-dice-ai-keeps-its-path-data-injected-bots-use-causeway.md) | DICE's AI keeps its own path data; bots bfo adds use causeway |
| [0007](decisions/0007-navigation-meshes-ship-pre-built.md) | navigation meshes ship pre-built with the release |
| [0008](decisions/0008-ported-games-default-to-dx10-and-dx11.md) | the ported games default to Dx10 and Dx11 |
| [0009](decisions/0009-v1-controller-support.md) | v1 supports Xbox, DualShock 4 and DualSense pads in every game |
| [0010](decisions/0010-setup-accepts-only-supported-file-versions.md) | Setup accepts only the game file versions bfo is built for |
| [0011](decisions/0011-mit-licence-with-an-lgpl-process-boundary.md) | bfo is MIT; LGPL code runs only in a separate process |
| [0012](decisions/0012-never-ship-ea-content.md) | bfo never ships EA content; it ships recipes |
| [0013](decisions/0013-never-bypass-ownership-checks.md) | bfo never bypasses ownership or copy-protection checks |
| [0014](decisions/0014-bots-coordinate-the-same-in-every-game.md) | bots coordinate the same way in every game; what they show follows the game |
| [0015](decisions/0015-uninstall-restores-the-pre-install-state.md) | a full uninstall restores the folder as it was before the install |
| [0016](decisions/0016-bot-protocol-0-4.md) | new bot action flags bump the bot protocol to 0.4 |
| [0017](decisions/0017-render-sync-fix-in-every-era.md) | the render dispatch deadlock fix is installed in every era |
| [0018](decisions/0018-the-opfor-repository-is-retired.md) | the OPFOR repository is retired |
| [0019](decisions/0019-mouse-aims-as-bfbc2-pads-as-each-console-original.md) | the mouse aims as BFBC2 PC in every game; a pad aims as each game's console original |

[The decision records' index](decisions/README.md) says how to add one.

### Generated
Files written by tools. Never edit them by hand.

| File | Generator |
|---|---|
| [tasks/TASKS.md](tasks/TASKS.md) | the suite's `bc2tools tasks`, from its task registry (`<suite>/tasks/registry/`) |

## Conventions
- The pages follow one documentation standard across the five repositories. [Write docs](dev/how-to/write-docs.md)
  gives the rules; `tools/docs-check` checks them (see `CONTRIBUTING.md`).
- Plans, defects and open questions are tasks in the suite's task registry, not pages. A page names the task code
  where work is open.
- `<suite>` stands for a bfbc2-tool-suite checkout beside this one. Its `spec/` holds the engine rules the pages
  cite by id (for example `ERA-NAT-3`).
