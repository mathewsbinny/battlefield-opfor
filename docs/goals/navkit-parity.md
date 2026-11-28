# Goal: NavKit, path data equal to DICE's

**Status:** in progress; checked 2026-11-28 (KB1). NavKit's build is fully in Rust (NK1 to NK6, NK5-rest). The
parity work continues: NKS-deep parts A to E done (D on 2026-11-27); PX1 (**issued**) carries OR16-rest, NavKit's
parity row and regression run in Rust (OR16's work-in-progress commit sits on PX1's branch); NKG-rest and NKM0 -
NKMn **queued**.

## What
NavKit replaces Kynapse's licence-locked generator. Its goal (ruled 2026-10-16) is 100 % content match with DICE's
path data for the levels that have it: the same walkable areas, connections and routes. Byte-identical files are not
required (order, ids, rounding and timestamps may differ). Parity is measured on content over DICE's 35 files, not on
bytes or proxy metrics.

Where it stands (the 15-level regression reference, NKS-deep D, 2026-11-27): ground 98.2 %, AI pairwise routes 95.6 %,
outlines 98.0 %, extra ground 8.3 %, over-connection 15.7 %, areas identical 5.2 %. Details in
[../engine/ai-navkit.md](../engine/ai-navkit.md) section 4.

On 2026-11-27 the user removed the clean-room rule for Kynapse: NKM0 reads Kynapse's map builder in BFBC2Game.exe
end to end on the decompiled database (DC0).

## Why
Bots need path data, and stock multiplayer maps ship with none.

## Sources
- [../plans/navkit-gaps.md](../plans/navkit-gaps.md) (the gap list in priority order) and
  [../research/navigation/README.md](../research/navigation/README.md) (NavKit's research narratives), moved from the
  suite in KB2 (2026-11-28).
- The ruling of 2026-10-16 and its update of 2026-11-27 ([../decisions/README.md](../decisions/README.md)).
- `<suite>/spec/formats/hpd.md` (HPD-*, KYM-*), `<suite>/spec/formats/kynapse.md` (KYN-*),
  `<suite>/spec/transforms/kynapse_generation.md` (KYG-*), `<suite>/spec/transforms/navkit.md` (XNAV-*),
  `<suite>/spec/engine/kynapse_runtime.md` (KYRT-*).
- `<suite>/rust/BENCHMARKS.md` sections NK3 to NK6, NKG1 to NKG3, NKS to NKS-deep E; `<suite>/ROADMAP.md` rows PX1,
  NKG-rest, NKM0 - NKMn (read 2026-11-28).
