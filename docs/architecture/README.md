# Architecture: the repositories and how they relate

**Current truth (2026-11-27).** Four live repositories, one of them being replaced, plus planned and retired ones.

| Repository | Role | Language | Licence | State |
|---|---|---|---|---|
| battlefield-opfor | the end-user client: hub, setup, the 32-bit engine host, the module VFS, the CLI | Rust | MIT | active; its own phase starts after the OR rounds and the xenolith migration |
| xenolith | the Xbox 360 to PC porting toolkit and shared formats | Rust | MIT, plus the LGPL XMA2 crate | active; receives the shared crates and port pipelines |
| bfbc2-tool-suite | authoring tools (map editor, NavKit), the proof harness (oracles, the specification) | Rust, some Python | MIT, plus the LGPL `bc2-xma` | active; version 0.37.0 |
| project-opfor-bfbc2 | the original BFBC2 mod: C++ `dinput8.dll` module, Python pipelines, research | C++, Python | private | being retired into the other three (MV0) |
| project-opfor-bfbc | the BFBC1 specifications | Markdown | private | reference |
| frostbite-tool-suite | a game-agnostic Frostbite 1.x studio grown from the suite | Rust | MIT | planned only |
| project-opfor-bf1943, operation-rising-sun | a native PC BF1943 client with its own bots, and its research | C99, C++ | private | **retired** 2026-11-27 |

Per-repository articles:
- [battlefield-opfor.md](battlefield-opfor.md)
- [xenolith.md](xenolith.md)
- [tool-suite.md](tool-suite.md)
- [project-opfor-bfbc2.md](project-opfor-bfbc2.md)
- [retired-and-planned.md](retired-and-planned.md)

## The three-repo plan
Decided by the user on 2026-11-27, after an analysis found xenolith's copies of the formats drifting (its DBX and FbRB
rewrites buggy), and battlefield-opfor without parity proof, copying its WW2 and Onslaught content from
project-opfor-bfbc2, sharing that project's Documents folder and unable to run from a clean install.

| Repository | After the plan |
|---|---|
| xenolith | the engine and Xbox porting toolkit: shared format crates, and the WW2, Onslaught and BFBC1 port pipelines as `engines/frostbite/ports/*` |
| bfbc2-tool-suite | the authoring tools and the proof harness; depends on xenolith |
| battlefield-opfor | the end-user project, building its content from xenolith's pipelines |

Order:
1. **Finish all OR rounds** (OPFOR's pipeline in Rust): OR10 to OR13 (the console port's stages 5 to 14), OR15 (one
   install ledger), OR16 (the remaining Python orchestration: the WW2 build driver, `rebuild_all`'s front end, the
   console port driver).
2. **Migrate to xenolith:** the shared format crates one at a time, using the suite's versions (not xenolith's
   rewrites); then the port pipelines, with their oracle tests gated on a game path; the suite then depends on xenolith.
3. **battlefield-opfor's phase:** safety and isolation (its own Documents folder, registry key and mutex; Rome files
   skipped; the host deployed; the cache seeded); the suite's ledger and installer adopted; WW2 and Onslaught built
   from xenolith's pipelines instead of copies; BFBC1 proven against DICE's PC data; the 272 crash guards triaged.
   Then GM2 / GM3, XBM, INP, HUB, UI4-UI7.

Rules: no xenolith or battlefield-opfor rounds before the OR rounds are done (fix rounds on battlefield-opfor are run
by the coordinator as needed); both have public remotes and are never pushed without the user's say-so. The
OPFOREngine.exe crash investigation is **on hold** until the user asks.

## Process boundaries in the client
```
OPFOR.exe (64-bit hub / launcher)      Setup.exe (64-bit setup and porting wizard)
        |                                   |  runs
        | starts                            v
        v                         utility/opfor-cli.exe (64-bit, MIT)
engine/OPFOREngine.exe (32-bit host)      utility/xenolith.exe (64-bit, LGPL boundary for XMA2 audio)
  maps the user's own BFBC2Game.exe
  (staged as engine/frostbite.bin) at 0x00400000,
  overrides its imports (VFS, network guard, branding),
  installs era-gated patches and guards
        |
        v
modules/<era>/ routed by the Win32 VFS (opfor-vfs)
```

## Dependency direction
xenolith at the bottom (platform, middleware, engines), the suite and battlefield-opfor above it. battlefield-opfor's
runtime crates (`opfor-host`, `opfor-launcher`, `opfor-setup`, `opfor-vfs`; `opfor-dll` was retired in HK1a) stay free of xenolith;
`opfor-cli` links xenolith's MIT crates. MIT and LGPL code meet only across a process boundary.

## Sources
- The user's three-repo decision of 2026-11-27 ([../decisions/README.md](../decisions/README.md)).
- `<xenolith>/docs/ECOSYSTEM_ROADMAP.md`, `<xenolith>/docs/ARCHITECTURE.md`.
- `README.md` (this repository's).
- [OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](../research/bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md).
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md).
- `<archive>/README.md` (the BF1943 retirement).
