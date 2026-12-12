---
title: Audio
type: explanation
audience: developer
status: current
owner: audio
last-reviewed: 2026-12-11
---
# Audio

This page explains how the BFBC2 PC engine (build 795745) finds and plays sound, which bad sound data crashes it, how
the announcer works, and how bfo converts Xbox 360 sound for it. Read it before you touch a sound conversion step or
a host hook on the sound path.

## The problem
bfo plays three Xbox 360 games (BFBC1, BF1943, Onslaught) on the PC engine. Their audio uses the console's codec and,
for BF1943, a different Wave layout. The PC engine crashes on some kinds of bad sound data, and it only voices events
it knows by name. The rules behind this page are the suite's spec chapters `<suite>/spec/engine/audio.md` (SND-*),
`<suite>/spec/engine/sound_graph.md` (SGR-*) and `<suite>/spec/formats/audio.md` (WAVE-*, XMA-*, XAS-*, IR-*).

## How it works

### Formats
- **The Wave resource** (WAVE-HDR-1, WAVE-SEG-1): a small header and up to three segments (intro, loop, outro). Each
  segment is either audio in memory, framed as an EA audio core stream (WAVE-STR-1, WAVE-STR-2), or a 44-byte stub
  whose audio is a separate streamed entry (WAVE-SEG-2).
- **PC codecs.** In-memory audio is EA-XAS v1: 4-bit ADPCM, 128 samples of one channel in 76 bytes (XAS-FRM-1,
  XAS-FRM-2). Streamed PC audio is EALayer3. No project tool reads or writes EALayer3, so streamed PC sounds stay as
  DICE made them.
- **Xbox 360 audio** (BFBC2 Xbox, BFBC1, BF1943) is EA-XMA: XMA2 packets in per-stream parts (WAVE-STR-4). BF1943's
  Wave header and its framing differ from BFBC2's (WAVE-HDR-2, WAVE-STR-3).
- **Impulse responses** (IR-HDR-1, IR-PART-1): a big-endian `irf1` header and FFT partitions. No PC reader is known.

### Where a wave's audio lives
- `IsStreaming` is true exactly when the audio is streamed (SND-WAVE-1). A converted wave whose audio was put in
  memory must say false.
- Streamed data lives only in the global streaming bundles, `streaming_sounds-00` and `streaming_vo_<lang>-00`
  (SND-WAVE-2). DICE streams every voice-over line.
- On-demand waves play only from their own bundle's partitions (SND-OD-1). A level that needs one copies it as an
  ordinary wave.
- At load the client sets up every sound partition of every bundle in the level's stack (SND-LOAD-1).

### The two sound crashes
| Fault | Cause | Rule |
|---|---|---|
| 0x49EDF4 | a level bundle carries streamed wave data (`_waveDataSns_<n>`) | SND-STRM-1 |
| 0xFF2AC2 | a sampler's wave reference resolves to nothing: a wave hidden by an earlier bundle's deleted marker, or an on-demand wave copied out of its bundle | SND-NULL-1 |

### Sound graphs and the mix
- Every sound partition is a node graph (SGR-WIRE-1). The game sets ports and graph parameters (speed, rpm,
  distance) and fires graph events (start, stop, fire, reload).
- Samplers play waves and processing nodes shape them (SGR-NODE-1); each node data class has a factory (SGR-NODE-2).
  Outputs and emitters place the sound in the world (SGR-OUT-1).
- The global mix holds sound states, the HDR mix, mixer groups, stream pools and master settings (SGR-MIX-1).

### The announcer and voice-over events
- A line is a row of a trigger set (`VOAsset` under `sound/vo_triggers/`). It resolves through the line banks
  `sound/vo/vo_<lang>` or `vo_common`. The kit's `VOTypes` choose the speaker (SND-VO-1). A level's own banks shadow
  the commons' (SND-VO-4), and level bundles hide other modes' trigger sets (SND-VO-5).
- Each game's announcer (SND-VO-2, SND-VO-3):

  | Game | Banks and trigger sets |
  |---|---|
  | BFBC2 | `mp_common`'s |
  | BFBC1 | `mp2_common`'s, loaded before `mp_common` |
  | Vietnam | `nam_common`'s and the `nam/` trigger sets |
  | BF1943 | the level's own banks and its own `vo/en-00` bundle |

- **The event enum** `VOEventType` has 125 values, 0 `ETLoiteringSquad` to 124 `ETNone` (SND-EVT-1); the table is
  at .rdata 0x01C33688. A BF1943 event with no name in this enum (`ETHeadshotKill`, `ETRoadkill`,
  `ETVehicleRepaired`, ...) cannot be expressed in data.
- **One raise, two systems** (SND-EVT-2 to SND-EVT-4). `VoiceOverSystem::raise` (0x637770) is called from 71 sites.
  There is a server system and a client system; the matcher (0x636010) matches by type and throttles by
  `PauseTime`. Captures, tickets and kills come from the client; round won or lost and vehicle kills from the server.
  The game's AI raises its events on the server system only.
- **A server line reaches the host's own client through the speaker's soldier** (SND-EVT-5, **static only**). The
  server system's play (0x66AD20) gives the line to the speaker's server soldier (0x6B93C0), which marks its ghost
  dirty (bit 0x200). Every client holding that ghost, the in-process host's own included, plays it through its client
  soldier (0x8BF720, then 0x8AE2F0). There is no separate voice-over message.
- **Vehicle sounds** (SND-VEH-1):

  | Sound | Where it is named |
  |---|---|
  | engine | `EngineComponentData.SoundEffect` / `SimpleEngineSoundEffect` / `SurfaceSoundEffect` |
  | horn | a weapon named `Horn` (there is no horn class) |
  | warnings | `VehicleEntityData.*WarnSoundEffect` |
  | traverse | `ChildComponentData.SoundEffect` |

  A null field gives a silent vehicle.

### Conversion: Xbox 360 sound to the PC
1. **Decode** EA-XMA as FFmpeg's `xma2` decoder does on its C path (`ffmpeg -cpuflags 0`; XMA-DEC-1). FFmpeg's SIMD
   path differs in the last bit on some samples depending on the CPU, so the C path is the reference. **Verified
   offline:** 4,657 XMA streams decode identical to that reference.
2. **Encode** EA-XAS with the least-squared-error encoder (XAS-ENC-1) in DICE's block length (XAS-BLK-1,
   XAS-BLK-2).
3. **Package** whole Waves and the streamed-sound archive with xenolith's `engines/frostbite` (`wavport.rs`,
   `sns.rs`). bfo runs `xenolith port-streaming-sounds` for the streamed sounds: `opfor-cli port-bfbc1` does it for
   BFBC1 unless `--skip-streaming` is given, and `opfor-cli port-bfbc1-streaming` runs that stage alone.

### Host hooks on the sound path
| Site | What the host does | Code |
|---|---|---|
| 0x00F909C0 (`PlayUiSound`) | plays BF1943's award stings, with the rank-up sting on the HUD | `crates/opfor-host/src/eras/pacific.rs` |
| 0x006EA340 | guards the voice-over set-up walk against null objects | `crates/opfor-host/src/levelfix/vo.rs` |
| 0x637770 | a development probe on the voice-over raise | `crates/opfor-host/src/voprobe.rs` |

The site records are in [host patching](../../../engine/host-patching/README.md).

## Design choices
- **The C path of FFmpeg is the reference decoder.** It is reproducible on every CPU. The Xbox's hardware decoder
  cannot be reproduced, and a one-bit difference is far below EA-XAS's own error.
- **The XMA decoder stays behind a process boundary.** The decoder is a translation of FFmpeg's code, so it is
  LGPL-2.1-or-later. xenolith keeps it behind its `xma` Cargo feature. `opfor-cli` depends on `x360-frostbite` with
  `default-features = false`, links no LGPL code, and runs the separate `xenolith` executable for streamed sounds.
  bfo itself stays MIT.

## Limits
- No listening test has confirmed in-memory voice-over lines, server-raised lines on the in-process host, or the
  converted BF1943 vehicle sounds. Treat them as **static only**.
- BF1943 events that `VOEventType` lacks cannot be voiced from data.
- The Wave header's flags and the stream-information blob are not decoded, and other XAS block lengths are untested.

## See also
- Spec: `<suite>/spec/engine/audio.md`, `<suite>/spec/engine/sound_graph.md`, `<suite>/spec/formats/audio.md`.
- Code: `crates/opfor-cli/src/port.rs` (the streamed-sound stage), `crates/opfor-cli/Cargo.toml`,
  `crates/opfor-host/src/eras/pacific.rs`, `crates/opfor-host/src/levelfix/vo.rs`.
- [Credits](../../../../CREDITS.md) for the licence of each component.
