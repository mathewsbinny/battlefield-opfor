# Audio

**Status:** written; checked 2026-11-28 (KB1). Almost all of it is **static only**: no sound in this article has been
confirmed by listening in game unless it says so (in-game tests paused since 2026-11-20).

How the BFBC2 PC engine (build 795745) finds and plays sound, what bad sound data does to it, the announcer, and how
the projects convert console sound for it. The rules are the suite's specification (SND-*, SGR-*, WAVE-*, XMA-*,
XAS-*, IR-*); this article summarises them and adds the per-era state.

## Formats
- **The Wave resource** (`WAVE-HDR-1`, `WAVE-SEG-1`): a small header and up to three segments (intro, loop, outro).
  Each segment is either audio in memory, framed as an EA audio core stream (`WAVE-STR-1`, `WAVE-STR-2`), or a
  44-byte stub whose audio is a separate streamed entry (`WAVE-SEG-2`). Waves are the most numerous resource type
  (216,393 entries in a full game copy).
- **Codecs.** PC in-memory audio is EA-XAS v1, 4-bit ADPCM, 128 samples of one channel in 76 bytes
  (`XAS-FRM-1`, `XAS-FRM-2`). PC streamed audio is EALayer3. No project tool reads or writes EALayer3, so streamed
  PC sounds stay as DICE made them. The Xbox 360's audio (BFBC2 Xbox, BFBC1, BF1943) is EA-XMA: XMA2 packets in
  per-stream parts (`WAVE-STR-4`). BF1943's Wave header and its SNR / SNS framing differ from BFBC2's
  (`WAVE-HDR-2`, `WAVE-STR-3`).
- **Impulse responses** (`IR-HDR-1`, `IR-PART-1`): a big-endian `irf1` header and FFT partitions. No PC reader has
  been found.

## Where a wave's audio lives, and the two sound crashes
- `IsStreaming` is true exactly when the audio is streamed (`SND-WAVE-1`). A converted wave whose audio was put in
  memory must say false. Five of OPFOR's converted Wake ambiences once broke this (2026-11-09).
- Streamed data lives only in the global streaming bundles: `streaming_sounds-00` and `streaming_vo_<lang>-00`
  (`SND-WAVE-2`). DICE streams every voice-over line.
- **0x49EDF4:** a level bundle that carries streamed wave data (`_waveDataSns_<n>`) crashes the load
  (`SND-STRM-1`). The suite's `mapexport check` refuses such a bundle.
- On-demand waves play only from their own bundle's partitions (`SND-OD-1`). A level that needs one copies it as an
  ordinary wave.
- At load the client sets up every sound partition of every bundle in the level's stack (`SND-LOAD-1`).
- **0xFF2AC2:** a sampler whose wave reference resolves to nothing crashes the client (`SND-NULL-1`). Known causes:
  - a wave hidden by an earlier bundle's deleted marker (`nam_common` hiding `mp_common` / `sp_common` weapon
    waves);
  - an on-demand wave copied out of its bundle.

  For this reason OPFOR's WW2 levels take their animation sound map from a Vietnam level. The spec still asks whether
  0xFF2AC2 also covers a missing mesh program (open).

## Sound graphs and the mix
- Every sound partition is a node graph (`SGR-WIRE-1`). Ports, connections, graph parameters (speed, rpm,
  distance) and graph events (start, stop, fire, reload) are set and fired by the game.
- Samplers play waves and processing nodes shape them (`SGR-NODE-1`). Each node data class has a factory
  (`SGR-NODE-2`). Outputs and emitters place the sound in the world (`SGR-OUT-1`).
- Voice-over trees, dialogue lines and trigger tables (`SGR-VO-1`).
- The global mix: sound states, the HDR mix, mixer groups, stream pools and master settings (`SGR-MIX-1`).
- Open: the nodes' run-time semantics, and the parameter ids per entity kind.

## The announcer and voice-over events
- A line is a row of a trigger set (`VOAsset` under `sound/vo_triggers/`). It resolves through the line banks
  `sound/vo/vo_<lang>` or `vo_common`. The kit's `VOTypes` choose the speaker (`SND-VO-1`).
- Each content set's announcer (`SND-VO-2`, `SND-VO-3`):

  | Content set | Banks and trigger sets |
  |---|---|
  | BFBC2 | `mp_common`'s |
  | BFBC1 | `mp2_common`'s, loaded before `mp_common` |
  | Vietnam | `nam_common`'s and the `nam/` trigger sets |
  | OPFOR's WW2 levels | their own banks (BF1943's lines merged into `vo_common` / `vo_en`) and their own `vo/en-00` bundle |

  A level's own banks shadow the commons' (`SND-VO-4`). Level bundles hide other modes' trigger sets
  (`SND-VO-5`).
- **The event enum** `VOEventType` has 125 values: 0 `ETLoiteringSquad` to 124 `ETNone` (`SND-EVT-1`). The table
  is at .rdata 0x01C33688. A BF1943 event with no name in this enum (`ETHeadshotKill`, `ETRoadkill`,
  `ETVehicleRepaired`, ...) cannot be expressed in data. This is why the KB follows 124 for `ETNone`
  ([contradictions K24](../../../issues/contradictions.md)).
- **One raise, two systems** (`SND-EVT-2`):
  - `VoiceOverSystem::raise` at 0x637770 is called from 71 sites. The constructor is at 0x633330.
  - There is a server system and a client system. The game's AI raises its events on the server system only.
  - The matcher at 0x636010 matches by type and throttles by `PauseTime` (`SND-EVT-3`).
  - Which side raises which event is in `SND-EVT-4`. Captures, tickets and kills come from the client; round won
    / lost and vehicle kills from the server.
  - **A server line reaches the host's own client through the speaking soldier's ghost** (`SND-EVT-5`, round DQ7,
    2026-11-28, static): the server system's play (0x66AD20) gives the line to the speaker's server soldier (0x6B93C0:
    one line at a time, a higher-priority line still playing refuses it), which marks its ghost dirty (bit 0x200);
    every client holding that ghost, the in-process host's own included, plays it through its client soldier
    (0x8BF720 -> 0x8AE2F0). There is no separate voice-over message. A speaker with no soldier or player is dropped.
    Still open: whether the server system's database holds the level's `VoiceOvers`, and a listening test.
- **Vehicle sounds** (`SND-VEH-1`):

  | Sound | Where it is named |
  |---|---|
  | engine | `EngineComponentData.SoundEffect` / `SimpleEngineSoundEffect` / `SurfaceSoundEffect` |
  | horn | a weapon named `Horn` (there is no horn class) |
  | warnings | `VehicleEntityData.*WarnSoundEffect` |
  | traverse | `ChildComponentData.SoundEffect` |

  A null field gives a silent vehicle. DICE's campaign Type 97 has all three engine fields null.

## Conversion: Xbox 360 sound to the PC
- **Decode** EA-XMA as FFmpeg's `xma2` decoder does on its C path (`ffmpeg -cpuflags 0`): `XMA-DEC-1`.
  - FFmpeg's default SIMD run differs by one in the last bit on some samples, depending on the CPU, so the C path
    is the reference.
  - The game's own Xbox hardware decoder cannot be reproduced. One bit is far below EA-XAS's error.
  - Proof (suite round PR1b-1c, 2026-11-22): 4,657 XMA streams, 1,039,009,766 samples, identical to ffmpeg 9.0.2
    `-cpuflags 0`.
- **Encode** EA-XAS with the suite's least-squared-error encoder (`XAS-ENC-1`) in DICE's block length
  (`XAS-BLK-1`, `XAS-BLK-2`). On the same recording the converter matches DICE's own conversions: median correlation
  0.992, level within 0.05 dB (OPFOR's audit, 2026-11-09).
- **Implementations:**
  - The suite: `rust/bc2-xma` (the decoder), `bc2_formats::wave` / `audioframe` and `bc2_convert::audio` (the
    codec). Its sound porter (`bc2_convert::soundport`) has run OPFOR's WW2 sound port since round OR8.
  - xenolith: `platform/x360-xma`, a copy of `bc2-xma`, and `engines/frostbite` (`wavport.rs`, `sns.rs`: whole
    Waves and the streamed-sound archive). `xenolith port-streaming-sounds` is the command battlefield-opfor runs.
- **Licence** (the user's ruling, 2026-11-22):
  - The decoder is a translation of FFmpeg's code, so it is LGPL-2.1-or-later. The rest of the suite and
    xenolith stay MIT.
  - In xenolith it sits behind the `xma` Cargo feature (default on in `x360-frostbite` and the `xenolith` app).
  - battlefield-opfor's `opfor-cli` depends on `x360-frostbite` with `default-features = false`, so it links no
    LGPL code. It runs the `xenolith` executable for the streamed sounds, and CREDITS.md excludes `x360-xma`.
- **The oracle ruling** (2026-11-22; regenerated cleanly in WW2-ORC1, 2026-11-23): the sound files in OPFOR's WW2
  oracles were re-recorded from ffmpeg's C path, and non-sound files had to stay identical. The rebuild oracle is now
  7,945 files and the install oracle 21,149 ([../deliverables/README.md](../../../deliverables/README.md)).

## Per-era state (2026-11-28)
- **BFBC2, Vietnam:** stock sound.
- **The Pacific War (built in project-opfor-bfbc2's pipeline):**
  - **Ported:** BF1943's menu music, loading loop and award stings; the jeep radios; ambience (22 partitions on
    Wake); impact and footstep sounds.
  - **Voice-over:** every event BFBC2 raises that BF1943 voices, the Japanese side in Japanese, and DICE's Japanese
    battle chatter. US battle chatter waits for the user's decision.
  - **Vehicle sounds:** built 2026-11-15 (the horns, BF1943's Chi-Ha engine set, the planes' warning, the .30 cal
    report).
  - **None of the voice-over or vehicle sounds has been heard in game.**
  - **Hand-held weapons:** the K98, Springfield and wrench use BF1943's sounds. The Garand, Thompson, M1911, Type 5
    and Type 100 keep DICE's campaign recordings; swapping them is the user's call.
  - **UI sounds:** BF1943's six front-end UI waves are not ported. How BFBC2's menus choose UI sounds is not decoded.
  - **Bombers:** their sounds are on the unmerged `ww2/air-raid` branch.
- **The Pacific War in battlefield-opfor's host:**
  - BF1943's award stings play through a hook on the UI sound player at 0x00F909C0, with the rank-up sting on the HUD
    (`crates/opfor-host/src/pacific.rs`).
  - The voice-over set-up walk at 0x006EA340 is guarded against null objects on WW2 kits
    (`crates/opfor-host/src/levelfix/vo.rs`).
  - A development probe watches the raise at 0x637770.
  - All three are audited in [host-patching/ww2.md](../../../engine/host-patching/ww2.md) and
    [host-patching/levelfix-vo.md](../../../engine/host-patching/levelfix-vo.md).
- **BFBC1:**
  - In battlefield-opfor's installed content (CA0 #11, 2026-11-27), the voice-over is silent: 6,449 of 6,570 Waves
    are 44-byte stubs.
  - `opfor-cli port-bfbc1` has a streamed-sound stage. It filters BFBC1's `streaming_sounds-00` to the referenced
    entries and runs `xenolith port-streaming-sounds`, unless `--skip-streaming` is given.
  - Whether CA0's install skipped that stage, or the stage leaves the stubs unresolved, is **to confirm**.
- **Onslaught:** the console maps' Waves are converted by the suite's console converter, EA-XMA to EA-XAS
  (`XCONS-SND-1`, `<suite>/spec/transforms/console.md`; [../eras/onslaught.md](../eras/onslaught.md)).

## Open questions (from the spec)
- Whether in-memory voice-over plays at all. OPFOR's 476 BF1943 lines are EA-XAS in memory, and no one has listened
  to them.
- Which bank the engine looks up first for the 40 Japanese lines that `vo_en` and `vo_common` share.
- Whether server-raised lines are heard on the in-process host.
- What a null person condition matches.
- What the engine does with the stock levels' absent `vo/<lang>` sources.
- The Wave header's flags, the stream-information blob, and whether other XAS block lengths load.

## Sources
- `<suite>/spec/engine/audio.md` (SND-*), `<suite>/spec/engine/sound_graph.md` (SGR-*, round SPG4, 2026-11-23),
  `<suite>/spec/formats/audio.md` (WAVE-*, XMA-*, XAS-*, IR-*).
- `<suite>/rust/BENCHMARKS.md` "PR1b-1c" (2026-11-22: the in-process XMA2 decoder); `<suite>/rust/bc2-xma/`.
- `<xenolith>/platform/x360-xma/README.md` (the licence), `<xenolith>/engines/frostbite/src/wavport.rs`, `sns.rs`.
- `crates/opfor-cli/src/port.rs` (`port-bfbc1`'s streamed-sound stage), `crates/opfor-cli/Cargo.toml`,
  `crates/opfor-host/src/pacific.rs`, `crates/opfor-host/src/levelfix/vo.rs`, [../../CREDITS.md](../../../../CREDITS.md).
- [WW2_SHADER_AUDIO_AUDIT.md](../../../research/opfor/WW2_SHADER_AUDIO_AUDIT.md) (2026-11-09: the converter against DICE),
  [WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md](../../../research/opfor/WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md),
  [EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md](../../../research/opfor/EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md),
  [PACIFIC_GAP_ANALYSIS.md](../../../research/opfor/PACIFIC_GAP_ANALYSIS.md) section 1.8 (2026-11-20).
- `<private>/opfor-research/research/WW2_VO_EVENTS_RE_2026-11-14.md` and `WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md`
  (private research notes; their facts are in SND-EVT-* and SND-VO-*).
- [CA0 report](../../../research/rounds/CA0_REPORT_2026-11-27.md) #11.
- [Decisions](../../../decisions/README.md): the XMA2 decoder's LGPL licence and the oracle sound ruling (both 2026-11-22).
