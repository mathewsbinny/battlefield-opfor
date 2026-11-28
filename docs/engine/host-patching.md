# Host patching: patch points, guards and crashes

**Status:** **stub**. Scope and sources only. The OPFOREngine.exe crash investigation is **on hold** until the user
asks.

## Scope
- How `OPFOREngine.exe` maps the user's BFBC2Game.exe (fixed base 0x00400000, no relocations, a small TLS block, no
  SafeSEH) and overrides its imports; why ordinal imports matter (MV0 #1).
- The OPFOR module's patch points: the spec lists 221 addresses; MV0 found 122 of OPFOR's 225 in battlefield-opfor
  (56 patch-point rows: 24 equivalent, 10 differ, 20 not applied, 2 superseded).
- The era-gated `levelfix/` guards (2 / 2 on BFBC2 and Vietnam, 6 / 6 on BF1943, 272 / 272 on BFBC1) and the
  three-repo plan's triage of the 272; the BFBC2-era Onslaught ports losing guards gated to BF1943 / BFBC1.
- Rules for patching: digests checked before writing (the GM probe), whole patches with every expected byte checked,
  hooks batched and committed with threads suspended.
- The crash index: fault addresses and what each means.
- The decompiled database (DC0): how a rule's cited address is checked, and the rule that no decompiled code is
  committed.

## Sources
- `<suite>/spec/engine/module.md` (MOD-*), `<suite>/spec/engine/crashes.md`, `<suite>/spec/engine/internals.md` (ENG-*),
  `<suite>/spec/engine/typeinfo/`.
- `<suite>/rust/BENCHMARKS.md` "DC0"; `<suite>/tools/decomp/README.md`.
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md) (headline 5, the patch-point counts).
- [OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](../research/bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md).
- [CPP_CODE_AUDIT.md](../research/opfor/CPP_CODE_AUDIT.md), `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 2.
- battlefield-opfor commits of 2026-11-26 (the BFBC1 SP guards).
