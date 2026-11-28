# xenolith

**Current truth (2026-11-27).** A pure-Rust Xbox 360 to PC porting toolkit, extracted from the suite's console
conversion stack. Rust 2024, a layered modular monolith, `unsafe_code = "deny"`, deterministic output, tests on
synthetic data only (no game data, no SDK headers).

## Layers
- `platform/`: `x360-containers` (STFS, XISO, XEX2), `x360-xma` (XMA2 decoder; LGPL-2.1-or-later as an FFmpeg port),
  `x360-xenos-shader` (microcode, disassembler, HLSL translator, CPU interpreter), `x360-xenos-texture`.
- `middleware/`: `x360-havok` (4.6.1 to 5.5.0, MOPP), `x360-granny`.
- `engines/frostbite` (`x360-frostbite`): textures, FbRB, DBX with an XML round trip, APT BIGF, meshes, terrain, EA-XAS
  / Wave audio, shader databases, aim animations, bundle porting; `bfbc1/`, the Frostbite 1.0 to 1.5 upgraders (DBX
  schema rules, height fields, Kynogon HPD v1 to v2, the sector-offsets builder, Bink unwrap, GUID-aware
  de-duplication); `menu_export` (BF1943 menu art, sounds, font).
- `apps/xenolith`: `xenolith.exe`, a GUI (egui) and a headless CLI.
- `design/tokens.json`: the suite's design-language colours.

## Its place in the plan
The bottom of the three-repo stack ([README.md](README.md)). Planned: `engines/frostbite-core` (schema-agnostic
readers and writers), the XMA crate behind an optional feature so MIT users can leave it out, and the port pipelines
as `engines/frostbite/ports/*`. The migration takes the suite's crate versions, not xenolith's rewrites, which drifted
and carry bugs (2026-11-27 analysis).

Longer-term ideas (its research document): LZX, PC export formats (DDS, WAV, glTF), more middleware (FMOD, Wwise,
XACT, Scaleform, Havok tag files), more engines (Unreal Engine 3 first).

## Known inconsistencies
Listed in [../issues/contradictions.md](../issues/contradictions.md): the BFBC1 height-field header value, BF1943's
platforms, a stale crate name in the XMA crate's README, and a proposed `x360-xex` crate that duplicates existing XEX2
support.

## Sources
- `<xenolith>/README.md`, `<xenolith>/docs/ARCHITECTURE.md`, `<xenolith>/docs/API_REFERENCE.md`,
  `<xenolith>/docs/ECOSYSTEM_ROADMAP.md`, `<xenolith>/docs/ENGINE_AND_MIDDLEWARE_RESEARCH.md`,
  `<xenolith>/QUICKSTART.md`, `<xenolith>/platform/x360-xma/README.md`.
