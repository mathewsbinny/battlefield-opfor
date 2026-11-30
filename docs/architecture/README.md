# Architecture: the repositories and how they relate

**Status:** written; checked 2026-11-28 (KB1).

**Current truth (2026-11-28).** Four live repositories (one of them being retired), one private repository, a data
root that is not a repository, and planned and retired repositories.

| Repository | Role | Language | Licence | Remote | State |
|---|---|---|---|---|---|
| battlefield-opfor | the end-user client: hub, setup, the 32-bit engine host, the module VFS, the CLI, this knowledge base | Rust | MIT (`LICENSE` since bfo-fix3) | public; never pushed without the user's say-so | active: fix round 4, HK1, XM1, SC1, DA0 **issued** |
| xenolith | the Xbox 360 to PC porting toolkit and shared formats | Rust | MIT, plus the LGPL `x360-xma` behind the `xma` feature | public; pushed by the coordinator only after its checks pass (2026-11-28) | active; XM2 and SC1 **issued**; receives the shared crates and port pipelines from XM3 |
| bfbc2-tool-suite | authoring tools (map editor, NavKit), the proof harness (oracles, the specification) | Rust, some Python | MIT, plus the LGPL `bc2-xma` | public | active; version 0.37.0 (OR13 takes 0.38.0) |
| project-opfor-bfbc2 | the original BFBC2 mod: C++ `dinput8.dll` module, Python pipelines | C++, Python | private | none | being retired into the other three (MV0; XM11 retires it); its documents left in DOC1 except `DEVELOPMENT_NOTES.md` (until OR13 merges) |
| battlefield-decomp-work | the private decompilations (`bfbc2-decomp`: DC0's database; `bf1943-decomp`) and OPFOR's decompiler-derived research (`bfbc2-decomp/opfor-research/`, moved there in DOC1) | data, Markdown | private | none, ever | the `<private>` placeholder in this KB |
| the data root | sources, extracted data, work, staging and installs, outside every repository (`BFBC2_DATA`, else `<projects>/_data`) | - | - | - | designed by DA0 (**issued**); not yet created on the development PC |
| project-opfor-bfbc | the BFBC1 specifications | Markdown | private | none | reference (copied into [../research/bfbc/](../research/README.md#other-document-sets)) |
| frostbite-tool-suite | a game-agnostic Frostbite 1.x studio grown from the suite | Rust | MIT | - | planned only |
| project-opfor-bf1943, operation-rising-sun | a native PC BF1943 client with its own bots, and its research | C99, C++ | private | - | **retired** 2026-11-27 |

Per-repository articles:
- [battlefield-opfor.md](battlefield-opfor.md)
- [xenolith.md](xenolith.md)
- [tool-suite.md](tool-suite.md)
- [project-opfor-bfbc2.md](project-opfor-bfbc2.md)
- [retired-and-planned.md](retired-and-planned.md)
- [OPFOR_README.md](../research/opfor/OPFOR_README.md): project-opfor-bfbc2's README body of 2026-11-27, a dated source (not current
  truth).

## The three-repo plan
Decided by the user on 2026-11-27, after an analysis found xenolith's copies of the formats drifting (its DBX and FbRB
rewrites buggy), and battlefield-opfor without parity proof, copying its WW2 and Onslaught content from
project-opfor-bfbc2, sharing that project's Documents folder and unable to run from a clean install. Round XM0
(2026-11-27) scored the coupling between the repositories and turned the plan into rounds XM1-XM11.

| Repository | After the plan |
|---|---|
| xenolith | the reusable Xbox 360 / Frostbite porting toolkit: `engines/frostbite-core`, `platform/*` (incl. `xenolith-ledger`), `middleware/*`, `engines/frostbite` + `engines/frostbite-shaders`, and `xenolith.exe` (stateless format/asset/shader converters; no OPFOR-specific mod recipes — user ruling 2026-11-29) |
| bfbc2-tool-suite | the authoring tools and the proof harness (the normative spec); depends on xenolith by tag |
| battlefield-opfor | the end-user project (host, VFS, launcher, setup, CLI, this KB), owning all four eras' install & port orchestration (BFBC2, BFBC1, Onslaught, BF1943/WW2 — user ruling 2026-11-29) on top of xenolith |
| battlefield-decomp-work | private, read-only to everything else; cited as `private:` by the spec and `<private>` here |

Allowed edges (XM0): the suite to xenolith; battlefield-opfor to xenolith; battlefield-opfor to the suite only through
xenolith or a versioned CLI; any repository to the data root through DA0's registry. Forbidden: xenolith to the suite
or battlefield-opfor; the suite to battlefield-opfor or OPFOR; a public repository using the private one as a build or
test input; MIT crates linking the XMA decoder without opting in; `sys.path` or sibling imports across repositories; a
lockfile resolved through a local patch; content copied between repositories.

Order:
1. **Finish all OR rounds** (OPFOR's pipeline in Rust): OR1-OR12, OR14 and OR15 are merged (OR15 on 2026-11-27,
   version 0.37.0); OR13 (the console port's last stages, version 0.38.0) and OR16 (the remaining Python
   orchestration) are **issued**, beside the Python exit PX1 and DP1.
2. **The xenolith migration (XM):** XM1 (battlefield-opfor hygiene: the lock without the local patch, the toolchain
   pin, `launch.ini` as a template, CI) and XM2 (xenolith CI, an MIT-only build, an `xma` feature in the suite's
   `bc2-convert`) are **issued**. XM3-XM11 wait for OR13, OR16, PX1, DP1, DA0 and SC1's SM3 work merged back into the
   suite's `bc2-shader`: the format crates family by family (XM3), the shader translator and the XMA crate (XM4), the
   ledger (XM5), the port pipelines (XM6-XM8), the suite stops locating OPFOR (XM9), battlefield-opfor builds its
   modules from the ports and drops the proxy's duplicates (XM10), OPFOR retired (XM11).
3. **battlefield-opfor's phase:** safety and isolation (most of MV0's list done in bfo-fix3; the licence logic
   deferred to the end by the user), the suite's ledger and installer adopted, WW2 and Onslaught built from
   xenolith's pipelines, BFBC1 proven against DICE's PC data, the guards triaged; then GM2 / GM3, XBM, INP, HUB,
   UI4-UI7 ([../plans/bfo-phase.md](../plans/bfo-phase.md)).

Rules: the coordinator runs fix, research and hygiene rounds (bfo-fix*, HK*, XM1 / XM2, SC1) outside that order.
battlefield-opfor is never pushed without the user's say-so; xenolith may be pushed by the coordinator once its checks
pass (the user, 2026-11-28). The OPFOREngine.exe crash investigation is **on hold** until the user asks.

## Process boundaries in the client
```
OPFOR.exe (64-bit hub / launcher)      Setup.exe (64-bit setup and porting wizard)
        |                                   |  runs
        | starts                            v
        v                         utility/opfor-cli.exe (64-bit, MIT)
engine/OPFOREngine.exe (32-bit host)      utility/xenolith.exe (64-bit, LGPL boundary for XMA2 audio)
  maps the user's own BFBC2Game.exe
  (staged as engine/frostbite.bin) at 0x00400000,
  overrides its imports (VFS, network guard, user data, branding),
  installs era-gated patches and guards
        |
        v
modules/<era>/ routed by the Win32 VFS (opfor-vfs)
```

## Dependency direction
xenolith at the bottom (platform, middleware, engines), the suite and battlefield-opfor above it. battlefield-opfor's
runtime crates (`opfor-host`, `opfor-launcher`, `opfor-setup`, `opfor-vfs`) stay free of xenolith;
`opfor-cli` links xenolith's MIT crates (`x360-containers`, and `x360-frostbite` without default features, so without
`x360-xma`) through a git dependency pinned to xenolith's rev e2bd23c. MIT and LGPL code meet only across a process
boundary. The `opfor-dll` proxy crate is retired (round HK1a, 2026-11-28).

## Sources
- The user's three-repo decision of 2026-11-27 and the push ruling of 2026-11-28 ([../decisions/README.md](../decisions/README.md)).
- [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md) (XM0, 2026-11-27: coupling scores, the target structure, XM1-XM11).
- `<xenolith>/docs/ECOSYSTEM_ROADMAP.md`, `<xenolith>/docs/ARCHITECTURE.md`.
- `README.md`, `Cargo.toml`, `crates/opfor-cli/Cargo.toml` (this repository's); the four repositories' branches
  and merges on 2026-11-28.
- [OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](../research/bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md).
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md).
- `<archive>/README.md` (the BF1943 retirement).
