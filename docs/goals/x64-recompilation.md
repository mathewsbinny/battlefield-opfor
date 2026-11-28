# Goal: a static x64 recompilation of BFBC2Game.exe

**Status:** written; checked 2026-11-28 (KB1). The first step, DC0 (the decompiled database of build 795745), is **completed** (2026-11-27). The
recompilation rounds RCX0-RCXn and the source-side oracles RC0-RC3 are **queued**.

## What
Ruled by the user on 2026-11-27:
1. Statically recompile BFBC2's 32-bit PC executable into an x64 executable.
2. Make the recompiled code readable: functions named, types applied.
3. Keep it private, so it can be modified.
4. Tune NavKit against it.
5. End users get a tool that only replays our instructions on their own BFBC2Game.exe. EA-derived code is never
   distributed; published material is limited to facts, recipes and tools.

The FLEXnet licence check is not bypassed and the copy protection is not stripped.

## Why
To escape the limits of patching a 32-bit binary, and to make a unified 64-bit host possible beside the BF1943 and
BFBC1 recompilations made by others (x64, with the guest memory in its own arena).

## What exists
DC0: a headless Ghidra database of the executable, 98,130 functions (71,051 trusted, 70.4 % of the executable's
bytes), classes from Frostbite's reflection (1,891 vtables, 11,893 functions placed in classes), 3,323 of the spec's
cited addresses imported. Only its build scripts and lookup tool are committed (`<suite>/tools/decomp/`); the
database lives in the private repository (`<private>`, battlefield-decomp-work's `bfbc2-decomp`, since DOC1); HK0
checked the host's 471 patch sites against it.

## Hard parts
Function and jump-table recovery; the 32 to 64-bit boundary (D3D 9/10/11 COM, Win32, middleware).

## Sources
- The ruling of 2026-11-27 ([../decisions/README.md](../decisions/README.md)).
- `<suite>/rust/BENCHMARKS.md` "DC0"; `<suite>/spec/README.md` "The decompiled database".
- `<suite>/ROADMAP.md` rows RCX0 - RCXn, RC0 - RC3, ER0 - ERn.
