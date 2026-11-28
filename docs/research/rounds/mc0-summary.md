# MC0: the menu command process and how to author the menus (2026-11-27)

> Summary of [MC0 report](MC0_REPORT_2026-11-27.md) (static research). Its derived dumps are EA bytecode and stay private.
>
> **KB1 (2026-11-28), later status:** finding 1's watchdog and the first console handshake answers landed in bfo-fix2
> (2c46139); finding 2's NaN-safe loops in bfo-fix2 (5575f3a); finding 9 settled at 50 ranks (EP0; PERS-WW2-2). Of
> the staged plan, nothing has started; XBM1 + UI0 are first.

## Findings (with corrections to XBM0)
1. After `legalDone` all three games wait for `exitIntroState`, sent only when the screen's intro list has played;
   BF1943's black screen is a stalled intro list. Fix: a host watchdog (done in bfo-fix2).
2. BFBC1's NaN hang: EventManager's remove-listener loop counts down an undefined length; the mouse code is not the
   cause. An undefined array extern hangs a movie the same way: always answer with an array.
3. The console list protocol is synchronous (setArray, setArrayCount 512, setArrayIndex 0, refreshArray, then an
   immediate read; again on `activeArrayReady`), so XBM4 drops from L to M.
4. Against the executable's tables: `quit` has a shared case; `isInParty` is in the table with no case; several
   console commands are not in the table at all.
5. The party sprite loops harmlessly whatever the answer.
6. The same class names hide different code per game (first-wins registration); a list of identical classes.
7. The PC main menu is a page host; the consoles keep screens as frame labels.
8. Every movie is 1280 x 720 with localisation keys.
9. A rank clash: BF1943 has 50 ranks (spec), not 25 (XBM0). Settle before GM3 (EP0 did: 50).

## The normalised command set
Pass at run time (logged); rename at conversion; remove at conversion (Xbox Live, per the ruling); constant externs;
the EA sign-in gate answered in the host without touching ownership; emulate the list, award, dog-tag and Gunrack
commands; events the host sends; new host commands `opforEnterMode` and `opforHub`. Detail:
[../engine/menus-apt.md](../../engine/menus-apt.md).

## Options
1. Faithful Xbox menus plus host emulation and the rewrite pass: the highest fidelity for the least work.
2. A stripped PC menu filled in: **rejected** (screens that don't map, class conflicts, most work).
3. Our own script and a host-owned data model: the view is the original movie, the logic ours with `opfor.*` classes;
   needs a fuller APT assembler (avm.rs lacks DefineFunction2, PushData, register ops, GetURL, GotoFrame2 and a
   `.const` / movie writer) and a compiler (an AS2-subset compiler in Rust, or MTASC plus an SWF-to-APT converter as a
   build-time-only GPL tool).

**Recommendation:** a per-screen hybrid on option 1; option 3's data contract adopted now for the XBM2 / XBM4
registries; option 3's script only for new screens (hub, Back buttons, PC video and key pages, an offline squad lobby);
the Gunrack by option 1 plus the host 3D path.

## Staged plan
XBM1 + UI0 (S), XBM2 (M), XBM3 (S-M), XBM4 (M), XBM5 / XBM6 (M / L), XBM7 (M), UI1 (M), UI3 (L), HUB4 / HUB5, GM2 / GM3.
Live runs L-MC1 to L-MC3.
