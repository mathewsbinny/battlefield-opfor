# xenolith

**Status:** written; checked 2026-11-28 (KB1) against xenolith main a59a8b5.

**Current truth (2026-11-28).** A pure-Rust Xbox 360 to PC porting toolkit, extracted from the suite's console
conversion stack. Rust 2024 (pinned to 1.100.0), a layered modular monolith, `unsafe_code = "deny"`, deterministic
output, tests on synthetic data only (no game data, no SDK headers). Public remote; the coordinator may push it once
its checks pass (the user, 2026-11-28). Eight commits on main, the last two XM0's README fix.

## Layers
- `platform/`: `x360-containers` (STFS, XISO, XEX2), `x360-xma` (XMA2 decoder; LGPL-2.1-or-later as an FFmpeg port),
  `x360-xenos-shader` (microcode, disassembler, HLSL translator, CPU interpreter), `x360-xenos-texture`.
- `middleware/`: `x360-havok` (4.6.1 to 5.5.0, MOPP), `x360-granny`.
- `engines/frostbite` (`x360-frostbite`): textures, FbRB, DBX with an XML round trip and an XML-to-DBX compiler, APT
  BIGF, meshes, terrain, EA-XAS / Wave audio, shader databases, aim animations, bundle porting; `bfbc1/`, the
  Frostbite 1.0 to 1.5 upgraders (DBX schema rules, height fields, Kynogon HPD v1 to v2, the sector-offsets builder,
  Bink unwrap, GUID-aware de-duplication); `menu_export` (BF1943 menu art, sounds, font). Its `xma` feature (on by
  default) is the only way in to `x360-xma`: battlefield-opfor builds it with `default-features = false`
  (e2bd23c, 2026-11-27).
- `apps/xenolith`: `xenolith.exe`, a GUI (egui) and a headless CLI.
- `design/tokens.json`: the suite's design-language colours.

## Known faults (XM0, 2026-11-27)
- **FbRB and DBX are rewrites of the suite's code, with bugs:** FbRB detects gzip by magic bytes instead of the
  zipped byte, drops `size2` (breaking RES entries and ondemand bundles) and loses DICE's padded layouts; DBX's
  `to_xml` prints floats as i32 bit patterns, `from_xml` turns number-like and true / false strings into numbers and
  booleans, and the string-table order is not DICE's. APT / BIGF exists in three implementations. battlefield-opfor
  inherits these through `xenolith.exe`. XM3 replaces them with the suite's code.
- **The Xenos shader translator has forked** from the suite's `bc2-shader` (the suite has the forward-jump emitter
  and XD2; SC1's `sc1` branch adds SM3 samplers and an `x360-frostbite-shaders` crate to xenolith only). XM4 merges
  them back, with SC1's work, into one.
- The XMA decoder is identical in the suite (`bc2-xma`) and here; Python-isms (`pyrepr` / `pyfmt`) were copied in.

## Its place in the plan
The bottom of the three-repo stack ([README.md](README.md)). XM2 (**issued**) adds its CI: fmt, clippy, the tests,
and an MIT-only build whose `cargo tree` must not list `x360-xma`. Planned: `engines/frostbite-core` (the suite's
formats moved in, XM3), the port pipelines as `engines/frostbite/ports/*` (XM6-XM8), semver tags, a versioned JSON
CLI contract for `xenolith.exe`, and a compatibility matrix.

Longer-term ideas (its research document): LZX, PC export formats (DDS, WAV, glTF), more middleware (FMOD, Wwise,
XACT, Scaleform, Havok tag files), more engines (Unreal Engine 3 first).

## Known inconsistencies
Listed in [../issues/contradictions.md](../issues/contradictions.md): the BFBC1 height-field header value (K6),
BF1943's platforms (K11), and a proposed `x360-xex` crate that duplicates existing XEX2 support. The XMA crate
README's stale crate name (K12) was fixed by XM0 (4cd72ce).

## Sources
- `<xenolith>/README.md`, `<xenolith>/Cargo.toml`, `<xenolith>/engines/frostbite/Cargo.toml`,
  `<xenolith>/docs/ARCHITECTURE.md`, `<xenolith>/docs/API_REFERENCE.md`, `<xenolith>/docs/ECOSYSTEM_ROADMAP.md`,
  `<xenolith>/docs/ENGINE_AND_MIDDLEWARE_RESEARCH.md`, `<xenolith>/docs/QUICKSTART.md`,
  `<xenolith>/platform/x360-xma/README.md`; its `git log` and branches `xm2`, `sc1` (2026-11-28).
- [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md).
