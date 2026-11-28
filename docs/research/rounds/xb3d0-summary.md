# XB3D0: the Gunrack, the 3D minimap, the list screens, removing Live and sign-in (2026-11-27)

> Summary of [XB3D0 report](XB3D0_REPORT_2026-11-27.md) (static research; extracted EA files deleted).
>
> **KB1 (2026-11-28), later status:** the round codes GR0-GR4 and MM0-MM2 were renamed **GRK0-GRK4** and
> **MMAP0-MMAP2** by the user (2026-11-27; the suite already used GR and MM), and are used below. The decisions this
> report asked for before LV3 were made on 2026-11-27: keep the achievements blade (trophies) and quick match; hide
> leaderboards and dog tags until LS4 / LS7; ownership checks never touched. BF1943's `requestLBList` /
> `requestFLList` over-read shim is in HK1 (**issued**, HK1a-6). No GRK, MMAP, LS or LV round has started.

## Headline
- The PC engine still contains the console's UI 3D scene system, fully compiled; only the movie glue is missing.
  The Gunrack and the 3D minimap can use the engine's own renderer ([../engine/ui-3d-scenes.md](../../engine/ui-3d-scenes.md)).
- BFBC1's 3D minimap path still runs as the HUD minimap's mode 1.
- The list screens need no engine patch: arrays are made by 0xF7C610 and the callback runs inline, so answers are
  synchronous.
- Every sign-in prompt and gate can be removed from the host alone; removing buttons needs in-place operand patches
  plus appended frame actions, with no decode shift.
- Several "online" items are ownership checks and are left alone.

## A. The Gunrack: rounds GRK0 (static, S), GRK1 meshes and textures (M), GRK2 per-scene shaders (M-L), GRK3 host glue and
the weapon row (M), GRK4 polish (S). Live runs L-GRK1 to L-GRK4.

## B. The 3D minimap: MMAP0 (static, S), MMAP1 one level (M), MMAP2 the other 7 MP and 7 SP levels (M). Risk: mode 1 unused
since BFBC1.

## C. The native list screens
Leaderboards (19 rows a page), friends, BFBC1 dog tags, BFBC1 awards (a 15 x 16 grid), BF1943 awards (8 x 6) and rank
data, BFBC1 saved games. Row schemas exact; DICE's own debug rows are fixtures. Data sources: `maps.ini` and the server
browser; the engine's SP save (a profile hook bypasses it today: likely bug); local stats; OPFOR's WW2 awards table.
BF1943's empty `requestLBList` / `requestFLList` arguments read past their end: shim them. Rounds LS0 (S), LS1 the
service core (M), LS2 server list (S), LS3 saves (S-M), LS4 leaderboards and friends (M), LS5 per-era careers and
BF1943's grid (M), LS6 BFBC1 award import and engine (L), LS7 BFBC1 dog tags (M).

## D. Removing Live and sign-in
The engine's presence, friends, messages, playgroup, join-session, gamer-card and browser jobs post EA requests that
never answer. Edit kinds: E1 value answers, E2 command remaps / drops plus an event filter, E3a / E3b operand flips in
platform guards, E4 appended frame actions that filter a page's menu arrays. Offline flow: on `readyToLogin` the host
sends `userLogin` then `settingsLoaded`; presence answered locally; TOS and account creation disappear; the EULA stays.
Flagged: the host patches the era setter's sign-in gate and the redeem popup unconditionally (an ownership flow behind
the Vietnam opt-in). Left alone: Coral Sea, trial and upsell (BF1943); veteran, redeem and retail / market weapon
popups (BFBC1); Vietnam's licence. Rounds LV0 (S), LV1 host E1 / E2 (S-M), LV2 the E3 table (S), LV3 the E4 filters
(M), LV4 live runs (S). Decided 2026-11-27 (it was an open question here): achievements and quick match kept;
leaderboards and dog tags hidden until LS4 / LS7.

## E. Order
Static first (GRK0, MMAP0, LS0, LV0); then LV1 and LS1-LS4 on XBM2's registries; then GRK1 / GRK2 and MMAP1; then GRK3; then
the rest. GRK is XBM6's Gunrack, LV is XBM3 plus UI3 edits, LS is XBM4, MMAP is new.
