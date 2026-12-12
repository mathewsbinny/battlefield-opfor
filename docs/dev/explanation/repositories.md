---
title: Repositories
type: explanation
audience: developer
status: current
owner: docs
last-reviewed: 2026-12-11
---
# Repositories

bfo is built from five public repositories and one private, local-only folder. This page explains what each one does,
how bfo depends on it, and the rules that keep the dependencies clean. Read it before you change a dependency pin or
move code between repositories.

## The problem
bfo needs format readers, converters, navigation, bot AI and authoring tools. Each of these is a large piece of work,
and some are useful outside bfo. Kept in one repository, they would tie every game-agnostic library to BFBC2, and
copies of shared code would drift apart. Split badly, the product would need a developer's tools at run time.

## The repositories
All five are public on GitHub. On a development machine they sit side by side in one projects folder.

| Repository | What it is | Language | Licence |
|---|---|---|---|
| `battlefield-opfor` (bfo, this one) | the product: Setup, the hub, the engine host, the bot DLL, the file router, `opfor-cli` | Rust | MIT |
| `xenolith` | the Xbox 360 to PC conversion kit: unpack, read, translate and repack console files (containers, textures, meshes, Havok, audio, shaders, Frostbite bundles and DBX) | Rust | MIT; its XMA2 decoder crate is LGPL-2.1-or-later |
| `bfbc2-tool-suite` (the suite) | the map editor, `bc2tools`, the DICE-fidelity specification (`spec/`), the task registry and the proof harness | Rust | MIT; its XMA2 decoder crate `bc2-xma` is LGPL-2.1-or-later |
| `causeway` | a navigation mesh library: bakes navigation data (`.cwnav`) from level geometry and answers path queries | Rust | MIT or Apache-2.0 |
| `nemesis` | a bot AI library: perception, decisions, squads and the protocol a game host speaks to it | Rust | MIT or Apache-2.0 |

One more folder holds the decompiled executables: `battlefield-decomp-work`. It is private, has no remote and never
will. Public text may take addresses and plain-language facts from it, but never code or decompiler names. The
suite's specification cites it as `private:`.

### xenolith
xenolith is layered:
- `platform/`: Xbox 360 containers (STFS, XISO, XEX2), the XMA2 decoder, the Xenos shader translator, texture
  formats, and `xenolith-ledger`, the install ledger bfo records its writes in;
- `middleware/`: Havok and Granny;
- `engines/`: Frostbite formats and the Frostbite 1.0 to 1.5 upgraders for BFBC1 and BF1943;
- `apps/xenolith`: `xenolith.exe`, the converter program Setup runs.

It holds stateless converters only. Game-specific install recipes and port orchestration belong in bfo.

### bfbc2-tool-suite
The suite is for authors and for proof:
- the map editor and `bc2tools`, its command line;
- `spec/`, the normative record of how DICE's engine and data behave, with rule ids that bfo's code and docs cite
  (for example `ERA-NAT-3`);
- `tasks/registry/`, the one task registry of every repository; it generates bfo's
  [TASKS.md](../../tasks/TASKS.md);
- the tiered test runner and the oracle data that prove conversions against DICE's own files.

### causeway and nemesis
causeway and nemesis are game-agnostic libraries. Anything specific to BFBC2 stays in bfo: the glue lives in
`crates/opfor-bots`, which reads the engine's state, feeds causeway and nemesis, and applies their decisions. See
[bot navigation](../../architecture/causeway-navigation.md) and [bots](../../engine/bots.md).

## How bfo depends on them
```text
                      battlefield-opfor
          /            |            |              \
     xenolith       causeway      nemesis      bfbc2-tool-suite
  (crates + exe)    (crates)      (crates)     (optional exe at run time)
         ^              ^                           |
         +--------------+------- pins --------------+
```

| Dependency | Where it is pinned | Used by | How |
|---|---|---|---|
| xenolith crates `x360-containers`, `x360-frostbite`, `xenolith-ledger` | `crates/opfor-cli/Cargo.toml`, git `rev` | `opfor-cli` | linked; `x360-frostbite` with `default-features = false`, so the LGPL XMA crate is not linked |
| `xenolith.exe` | built by the release workflow from the same `rev`, with the `xma` feature | Setup, `opfor-cli` | run as a separate process from `utility/` |
| causeway crates (`causeway-format`, `-runtime`, `-steer`, `-nemesis`, `-build`) | `crates/opfor-bots/Cargo.toml`, git `rev` | `opfor-bots` (`opfor_bots.dll`) | linked |
| nemesis crates (`nemesis-proto`, `-core`, `-nav`, `-ai`) | `crates/opfor-bots/Cargo.toml`, git `rev` | `opfor-bots` | linked |
| the suite's `bfbc2.exe` | an optional copy in `utility/`, checked by version (`crates/opfor-cli/src/suite_cli.rs`, minimum 0.39.0) | `opfor-cli` | run as a separate process for the tools that still live in the suite (NavKit, the stock-multiplayer bot layer) |

The committed `Cargo.lock` resolves every git dependency at its pinned revision, so a clean clone builds with
`cargo build --locked`. To build against a local checkout of xenolith, see
[build and test](../tutorials/build-and-test.md).

The suite depends on xenolith by tag and on causeway by revision (`rust/Cargo.toml`). Neither xenolith, causeway nor
nemesis depends on bfo or the suite.

## Design choices
- **Dependencies point one way.** Allowed: bfo to xenolith, causeway, nemesis and (as a program only) the suite; the
  suite to xenolith and causeway. Forbidden: xenolith, causeway or nemesis to bfo or the suite; the suite to bfo; any
  public repository using the private folder as a build or test input; content copied between repositories.
- **Pins, not branches.** bfo pins each git dependency to one revision. New dependency code is pushed to its public
  remote first, then the pin is bumped. A lock resolved through a local patch is never committed; CI checks it.
- **MIT and LGPL meet only across a process boundary.** See
  [ADR 0011](../../decisions/0011-mit-licence-with-an-lgpl-process-boundary.md).
- **The product does not need the authoring tools.** Navigation meshes ship pre-built, so players need no suite
  ([ADR 0007](../../decisions/0007-navigation-meshes-ship-pre-built.md)).

## Limits
- bfo can still call the suite's `bfbc2.exe` for tools that have not moved yet. Removing that need is open work
  (`SETUP-03`, `NAV-02`).
- bfo pins xenolith by revision and the suite pins it by tag, so the two can differ. Check both when a format changes.

## See also
- [Product scope](product-scope.md)
- [Architecture](../../architecture/battlefield-opfor.md): bfo's own processes and crates.
- [Crates](../reference/crates.md): every crate in this workspace.
