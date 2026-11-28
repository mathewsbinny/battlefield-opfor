# Audio

**Status:** **stub**. Scope and sources only.

## Scope
- Wave resources, EA-XAS, streaming sounds, impulse responses; the announcer and voice-over (VO event types:
  125 entries, `ETNone` 124).
- Sound graphs and the mix.
- Conversion: Xbox EA-XMA (XMA2) decoded in Rust (FFmpeg-derived, LGPL) and re-encoded to EA-XAS; the oracle ruling
  that sound files match ffmpeg's C path.
- Per-era state: BFBC1's VO is stubbed (6,449 of 6,570 Waves are 44-byte headers, CA0 #11); BF1943's mixed weapon
  sounds and unported front-end UI sounds; the exported level's announcer follows its profile (E3c).

## Sources
- `<suite>/spec/engine/audio.md` (SND-*), `<suite>/spec/engine/sound_graph.md` (SGR-*), `<suite>/spec/formats/audio.md`
  (WAVE-*, XMA-*, XAS-*, IR-*).
- `<suite>/rust/BENCHMARKS.md` "PR1b-1c".
- `<private>/opfor-research/research/WW2_VO_EVENTS_RE_2026-11-14.md`, [WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md](../research/opfor/WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md),
  [EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md](../research/opfor/EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md).
- [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md) #11.
