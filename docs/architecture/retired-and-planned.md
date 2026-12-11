# Retired, reference and planned repositories

**Status:** written; checked 2026-11-28 (KB1).

## Retired: project-opfor-bf1943 and operation-rising-sun (2026-11-27)
- **What they were:** a standalone offline PC client for BF1943 (XBLA) by static recompilation to x64 with new
  platform back ends, and with our own navigation and bots (`rsnav`, a C99 runtime; `rsbot`, a bot core; `navhost`,
  an emulator adapter); and its research workspace.
- **Why retired:** a third-party x64 static recompilation (BF1943 Reborn) now covers the native client, and
  battlefield-opfor runs BF1943's content in the BFBC2 engine, whose AI is to provide the bots.
- **State at retirement:** only navigation and bot code existed (no engine or rendering). Off-game tests: soldiers
  followed 168 of 168 standard routes, vehicles all simulated routes, planes 374 of 374 simulated runs (plane values
  estimated). rsbot and navhost never ran in game. Research found BF1943 has no runtime navigation, map builder or bot
  controller: its 18 AI order entities have no creators.
- **What is kept:** a git bundle per repository and their documents, outside every repo (`<archive>`). The BF1943
  decompilation moved on 2026-11-27 from the archive to `battlefield-decomp-work/bf1943-decomp` (private, beside
  `<private>`) and is never a source. bf1943-tool-suite is retired (2026-12-10): its GitHub repository is archived read-only, a git bundle is kept in `<data>/archive/projects/bf1943-legacy/`, and the local folder (with its `work/`) is deleted. The suite keeps the bundle reader's reference copy (`<suite>/rust/bc2-formats/reference/fbrb1943.py.txt`, SHA-1 pinned).
- **Its lessons for battlefield-opfor:** navigation built for all four BF1943 maps from Havok 4.6.1 collision with
  soldier parameters (radius 0.35 m, step 0.37 m, height 1.8 m, 45 degrees, water 1.4 m); Coral Sea's South Base flag
  is on walkable rock; Iwo Jima's beach pocket is an AI no-go zone; destruction edges are not exported. Measured BF1943
  movement: run 4.33 m/s, sprint 5.9 m/s, crouch 2.0 m/s, jump 1.26 m, 30 server ticks per second.

## Reference: project-opfor-bfbc
Five specifications (2026-11-23 to 2026-11-26), no code that ships:
- the BFBC1 behaviour specification (as shipped: modes, kits, ranks, maps);
- the BFBC1 porting specification and viability (v2.1: "ported and booting");
- the BF1943 software specification and port gaps (the 147-item status, gaps G1 to G22);
- the unified architecture and hub design (four modes, the hub, the module layout);
- the rehosted engine architecture (`OPFOREngine.exe` replacing the proxy DLL, milestones 1 to 4).

Several statements in them disagree with each other or with newer findings
([../issues/contradictions.md](../issues/contradictions.md)).

## Planned: frostbite-tool-suite
A game-agnostic Frostbite 1.0 to 1.5 studio (map editor, DBX / FbRB / navmesh studio) with game profiles for bfbc1,
bf1943, bfbc2 and moh2010, grown from bfbc2-tool-suite, bf1943-tool-suite and the MOH research; it exports
`modules/<mod>/` packages into battlefield-opfor. Not started; MG0 plans it (queued for after the BFBC2 editor is
complete). XM0's target structure (2026-11-27) has no fourth public repository: the shared Frostbite code goes to
xenolith's `engines/frostbite-core`, so whether frostbite-tool-suite stays a separate repository is for MG0 to decide.

## Sources
- `<archive>/README.md`, `<archive>/project-opfor-bf1943/docs/`, `<archive>/operation-rising-sun/docs/`.
- [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md) (the target structure).
- The five specifications, copied in full from `<bfbc>/*.md` into [../research/bfbc/](../research/README.md#other-document-sets).
- `<xenolith>/docs/ECOSYSTEM_ROADMAP.md`.
