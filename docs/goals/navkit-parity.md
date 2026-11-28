# Goal: NavKit, path data equal to DICE's

**Status:** NavKit's build is fully in Rust (NK1 to NK6, NK5-rest). The parity work continues: NKS-deep parts A to E
done; NKG-rest, NKS-deep's leftovers, NKM0-NKMn **queued**. OR16 (the parity row in Rust) is in progress
(**to confirm**: it has a work-in-progress commit but was not named as issued).

## What
NavKit replaces Kynapse's licence-locked generator. Its goal (ruled 2026-10-16) is 100 % content match with DICE's
path data for the levels that have it: the same walkable areas, connections and routes. Byte-identical files are not
required (order, ids, rounding and timestamps may differ). Parity is measured on content over DICE's 35 files, not on
bytes or proxy metrics.

On 2026-11-27 the user removed the clean-room rule for Kynapse: NKM0 reads Kynapse's map builder in BFBC2Game.exe
end to end on the decompiled database (DC0).

## Why
Bots need path data, and stock multiplayer maps ship with none.

## Sources
- The ruling of 2026-10-16 and its update of 2026-11-27 ([../decisions/README.md](../decisions/README.md)).
- `<suite>/spec/formats/hpd.md` (HPD-*, KYM-*), `<suite>/spec/formats/kynapse.md` (KYN-*),
  `<suite>/spec/transforms/kynapse_generation.md` (KYG-*), `<suite>/spec/transforms/navkit.md` (XNAV-*),
  `<suite>/spec/engine/kynapse_runtime.md` (KYRT-*).
- `<suite>/rust/BENCHMARKS.md` sections NK3 to NK6, NKG1 to NKG3, NKS to NKS-deep E.
