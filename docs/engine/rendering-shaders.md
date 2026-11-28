# Rendering and shaders

**Status:** **stub**. Scope and sources only. Shader coverage round SC1 is **issued** (to confirm); its result should
feed this article. The shader state per era is summarised in
[../eras/bf1943-pacific-war.md](../eras/bf1943-pacific-war.md) and [../eras/bfbc1.md](../eras/bfbc1.md).

## Scope
- The D3D 9 / 10 / 11 renderer: one draw per mesh part, the `<mesh>/<shader>` entry, the crash when a part has no
  program for its vertex layout (0x98BD6E), draw order, view-distance depth.
- Terrain patches, roads and decals, the sky dome, weather states, post-processing, HBAO, shadow cascades.
- The level shader databases (compiled code only), their binding tables and parameter blocks.
- BF1943's Xenos microcode translated to HLSL for Dx10 / 11 (the suite's translator); Dx9 keeps donor programs today.
- Classifying a shader by its compiler string (DICE's HLSL 9.27.952.3022 against our pipeline's 10.1), as CA0 did.
- The game-accurate editor view (`bc2-render`) and what still needs a RenderDoc capture (sun, exposure, fog).

## Known facts to carry in
- The CA0 shader ranking (Gunrack, BFBC1 mp_beachhead_day1 with an Xbox shaders partition, BF1943 hand-held weapons,
  BF1943 Dx9 soldiers, Wake water, BFBC1 minimap collections, rifle grenades, stragglers).
- The stale memory claim that Dx9 and the WW2 soldiers are not translated
  ([../issues/contradictions.md](../issues/contradictions.md)).

## Sources
- `<suite>/spec/engine/rendering.md` (RNDR-*, 45 rules), `<suite>/spec/engine/lighting.md` (LIGHT-*),
  `<suite>/spec/engine/weather.md` (WTH-*), `<suite>/spec/formats/shaderdb.md` (SHDB-*, XENOS-*),
  `<suite>/spec/transforms/shaders.md` (XSH-*).
- `<suite>/rust/BENCHMARKS.md` sections R5d, R5e, XD2, OR3a-OR3c.
- [WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md), [WW2_SHADER_AUDIO_AUDIT.md](../research/opfor/WW2_SHADER_AUDIO_AUDIT.md),
  the `WAKE_*` reports in [../research/opfor/](../research/opfor/README.md) (the November 11-12 visual reviews).
- [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md).
