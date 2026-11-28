# WW2 VO events: where BFBC2Game.exe raises VOEventType values (RE, 2026-11-14)

> **KB4 (2026-11-28):** cleaned public copy of the private source (`<private>/opfor-research/research/WW2_VO_EVENTS_RE_2026-11-14.md`); decompiled code, decompiler auto-names and reconstructed script removed, every fact, finding, decision, date and address kept. The original's C / C++ signatures and the probe's code are rewritten as plain descriptions. Addresses rechecked in DC0's database on 2026-11-28: the raise function 0x00637770, the matcher 0x00636010, 0x00637380, 0x00636C80, 0x00637600, 0x00637710, 0x0057D380, 0x0073EB90, 0x008C7190, 0x0067E3F0, 0x006805B0, 0x008E9AF0, 0x008F0610, 0x00800CF0, 0x005ACA80, 0x0086C070, 0x005756A0, 0x0076E430, 0x00633330, 0x00547BF0 and 0x007FF060 are function starts. Every "call" address of section 3 is an instruction inside its function; DC0 splits three of the long functions, so it places 0x00575BE3, 0x005763FE, 0x00576450, 0x005764C2 and 0x00576683 in a function starting at 0x005756CE (just after the handler's entry 0x005756A0), 0x005ACD82 in one at 0x005ACCD8, and 0x008012C3 and 0x00801636 in one at 0x00800F47; 0x00800D98 and 0x008ECD94 are in no function DC0 has, and 0x00548324 is inside the function at 0x00548220.

Static reading of `<opfor>/game/BFBC2Game.exe` (32-bit, image base 0x400000). I used pefile + capstone with a full linear
sweep of `.text` and `ctr`, plus the headless Ghidra project for spot checks. Nothing was run or patched. This answers
the open question in [WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md](WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md) 2.4 step 1.

Confidence key: **H** = read directly from code or data, **M** = strong inference, **L** = guess.

## 1. The enum (H)

- The table at `.rdata` 0x01C33688 has 24-byte entries. Entry +0 is the name pointer and **entry +0x10 is the value**.
  The value equals the table index for every entry.
- There are **125 entries**. ETPlayerOnFire is 123 (0x7B), and **ETNone is 124 (0x7C)**, not 123 as the earlier doc
  says. Correct 2.2 of that doc.
- The values asked about:
  - ETThrowGrenade 9, ETIncomingGrenade 0x0B, ETSoldierFire 0x0E, ETSoldierKilled 0x11, ETAvengeKill 0x14
  - ETVehicleKilled 0x16, ETSpottedObject 0x32, ETPlaceAttackFocusPoint 0x3A, ETPlaceDefendFocusPoint 0x3B
  - ETWonCapturePoint 0x3E, ETLostCapturePoint 0x3F, ETRoundWon 0x40, ETRoundLost 0x41
  - ETTicketsLow 0x42, ETReachTicketPercentage 0x43, ETTicketsMirror 0x44, ETPlayerEnterEntry 0x54
- Type objects:
  - The VOEventType TypeInfo is 0x01C047BC.
  - The `VOEvent` class TypeInfo is 0x01C04C54, with vtable 0x01470488.
  - `VOEvent` fields: **EventType +0x1C**, PauseTime +0x18, Rows +0x20.
- Only three data fields have the VOEventType type:
  - `VOEvent.EventType`
  - `TicketCountPercentage.VOEvent` (+0x0). Its struct is {VOEvent, TicketLossPerMin +4, MaxPercentOfTicketsLeft +8},
    and it is the element type of `TicketCounterEntityData.TicketPercentages` (+0x84).
  - `RankLevelData.VOEvent` (+0x10)

## 2. The raise function: the voice-over system's raise, at 0x00637770 (H)

- **Shape.** A member function of the voice-over system (`this` in ECX) with five stack arguments: the event type,
  the inflictor player, the victim player, a pointer to a three-float position, and a mode flag. It pops 0x14 bytes
  on return. The position is read unconditionally, so it must not be null. The mode flag picks the play path: the
  function at 0x00637710 if set, else the one at 0x00637600.
- **Player arguments.** `inflictor` and `victim` are **Player objects** (ServerPlayer or ClientPlayer): team at +0xA8,
  player id at +0x154. These are the same layouts that killprobe uses. Either argument may be 0.
- **Two instances of one class.** Both are built by the constructor at 0x00633330, size 0x60.
  - **Server:** the member at +0x54 of the object the getter at 0x00547BF0 returns. That getter returns the static
    object 0x01566B18, so the pointer sits at **0x01566B6C**.
  - **Client:** the member at +0x30 of the object the getter at 0x007FF060 returns. That getter returns 0x015713D8,
    so the pointer sits at **0x01571408**.
- **Matching.** The raise calls the matcher at **0x00636010**, a member function of the system's event database
  (the system's member at +4) taking the type, a parameter block, an output row list and a maximum of 100; it pops
  0x10 bytes and returns the number of matched rows.
  - It walks every loaded VOAsset's events and keeps those whose EventType (VOEvent +0x1C) equals the type. **There
    is no range check and no table indexed by type.**
  - It skips an event if its PauseTime has not elapsed since it last played.
  - Matched rows go on to the play path 0x637380, then the sink 0x636C80, which queues the line on a timed list.
- **Hook point:** 0x637770, bytes `55 8B EC 83 E4 F0`. These are three whole instructions: push ebp; mov ebp, esp;
  and esp, -16. The next instruction is `81 EC A4 0D 00 00`.
- There is **one** call path. There are 71 direct call sites of 0x637770, no indirect references, and two forwarders:
  - **AI path.** The interface at 0x01890374 has vtable 0x014197AC, and its slot +4 is 0x57D380, a stdcall function
    taking the type and two entities. It asks each entity for its player (entity vtable slot +0x74), then calls the
    raise on the **server** system. It has about 30 Kynapse AI sites: Contact, TakingCover, Readiness,
    ReceivedNewOrder and so on. Some take their type from runtime structs.
  - **Award HUD.** 0x73EB90 (vtable 0x0142B774, the client "uAward" popup) raises its 6th argument. That is probably
    `RankLevelData.VOEvent` (ETRank*) (M).

## 3. Where each asked-for type is raised

"S" means the server VO system, "C" means the client VO system.

| Type | Raised? | Site (function, call) | Notes |
|---|---|---|---|
| ETWonCapturePoint 0x3E | **yes, C** (H) | 0x8C7190, call 0x8C71DD | Client capture point state update (from 0x8ECD94, replicated flag bit 4). If the owner team (capture point +0x68) is nonzero and the byte at +0x112 is 0: Won if the local ClientPlayer's team equals the owner, else Lost. inflictor = local player, pos = flag transform +0x30 |
| ETLostCapturePoint 0x3F | **yes, C** (H) | same function, call 0x8C71FF | Fires for every enemy capture, including flags the player's team never held (M) |
| ETRoundWon 0x40 | **yes, S** (H) | 0x67E3F0, call 0x67E53A | A ServerTicketCounterEntity hits 0 (0x6805B0 jumps to 0x67E3F0 on the *other* counter; also from 0x548324). inflictor = the **first player found** on the winning team |
| ETRoundLost 0x41 | **yes, S** (H) | same function, call 0x67E5AC | First player found on the losing team |
| ETTicketsLow 0x42 | **data only, C** (H) | 0x8E9AF0, call 0x8E9B7C | Client ticket counter: when the replicated `TicketPercentages` index changes (0x8F0610), it reads the entry's `VOEvent`. ETNone: nothing. Local player on the counter's team: raises that VOEvent. Otherwise: raises **ETTicketsMirror** |
| ETReachTicketPercentage 0x43 | **data only, C** (H) | same | Wake's BF1943 data puts ETTicketsLow at 20 % and ETReachTicketPercentage at 80 % ([AIR_SUPERIORITY_RE](../AIR_SUPERIORITY_RE_2026-11-14.md) 1.3). They are raised only if our TicketCounterEntityData keeps those entries |
| ETTicketsMirror 0x44 | **yes, C** (H) | 0x8E9AF0, call 0x8E9B9C (pushes 0x44) | The enemy team's counter crossed an entry whose VOEvent is not ETNone |
| ETSoldierKilled 0x11 | **yes, C and S** (H) | C: client message handler 0x800CF0 (message type 0x25; killer at message +0x20, victim at +0x24), call 0x8012C3. S: 0x5ACA80, call 0x5ACD82 | On S, a victim of kind 5 (a vehicle) gives ETVehicleKilled instead |
| ETAvengeKill 0x14 | **yes, S** (H) | the kill scoring 0x86C070 (killprobe's), call 0x86C729 | inflictor = the scoring player, victim = the function's second stack argument. ETSaviourKill comes from the same function, call 0x86CA85 |
| ETVehicleKilled 0x16 | **yes, S** (H) | server message handler 0x5756A0 (vtable slot at 0x014176D0), call 0x575BE3; also 0x5ACD82 | No client site |
| ETSpottedObject 0x32 | **yes, C** (H) | 0x800CF0, call 0x800D98 | |
| ETThrowGrenade 9 | **yes, S** (H) | 0x5756A0, call 0x5764C2 | |
| ETIncomingGrenade 0x0B | **yes, S** (H) | 0x5756A0, call 0x576683 | |
| ETPlayerEnterEntry 0x54 | **yes, C** (H) | 0x800CF0, call 0x801636 | |
| ETPlaceAttackFocusPoint 0x3A | **yes, C** (H) | 0x76E430, calls via 0x76E70B / 0x76E733, raise at 0x76E74B | Attack or Defend, depending on the target's team and 0x73F960 |
| ETPlaceDefendFocusPoint 0x3B | **yes, C** (H) | 0x76E430, raise at 0x76E74B (0x3B pushed at 0x76E746) | |
| ETSoldierFire 0x0E | **yes, S** (H) | 0x5756A0, call 0x575B7F | No client site. The MP player-fire events are ETPlayerStartedFiring 0x4C and others on C (0x800CF0) |

**Open (M/L): is a server raise heard on our host?** The server system has its own sink queue, and I found no VO network
message (no type name or string). In stock MP, players' chatter comes from the client set (the ETPlayer*, ETOrder*,
Spotted and Killed events in 0x800CF0). The server set (SoldierFire, grenades, VehicleKilled, AvengeKill, RoundWon /
Lost) is mainly the SP and AI path. On the in-process host (hostMultiplayerLocal), the server system may play locally,
or it may play nothing. The probe below answers this. Also unverified: whether the server system's DB loads the level's
`VoiceOvers` at all. The probe's matcher count shows it.

## 4. A DLL carrier (headshot, roadkill, repaired, spawned)

**Call.** Call the raise at 0x637770 (or the hook's trampoline) on a voice-over system with the carrier type, the
killer player, the victim player, a pointer to a position and mode 0, using a fastcall shim (the system in ECX, a
dummy EDX).

- The system: use the **client** system (the pointer at 0x01571408) for audible lines (H that it plays). Otherwise use
  the server system (the pointer at 0x01566B6C).
- `inflictor` / `victim`: Player objects from the same side as the system. Use ClientPlayers with the client system.
  They must not be soldiers.
- `pos`: three floats, for example the soldier transform +0x30 as the exe uses it, or zeros as 0x5ACA80 passes.

**Best trigger:** inside the 0x637770 detour itself.

- When the type is 0x11 and the return address is 0x8012C8 (client kill), and the DLL knows that the kill was a headshot
  or a roadkill, call the original a second time with the carrier type and the same arguments. Same thread, same
  players, no lifetime issue.
- The headshot flag lives on the server side (game event +0xB8, the 0x86DC90 argument). Pass it across keyed by the
  victim id (+0x154) (M).
- Spawned and repaired have no VO site to piggy-back on. Raise them from the DLL's own spawn or repair hooks, on the
  thread that owns the system.

**Spare values.** These have no raise site found and are not used by WW2 data:

- ETGold 40 (0x28), ETLookAtPlayer 41 (0x29), ETSharedExpectedInformation 33, ETForgotKnownObject 37.
- These are M only. Some AI sites take their type from a register or struct (0xECF312 reads it from the ESI object's
  +0x64), so a rare AI raise cannot be fully ruled out. The AI path goes only to the server system, though.
- **Avoid 1 and 3** (the earlier doc's proposals). ETLaserDesignator is raised at 0x576450 / 0x5AF82D, and
  ETTracerDartAttached at 0x5763FE (server). Both are harmless in WW2, which has no such gadgets, but they are not
  free.

**Risks:**

- **Threads.** Server and client may run on different threads. Raise only on the owning thread.
- **Null position.** `pos` must be non-null.
- **Lifetimes.** Player pointers must be live. Do not cache them across frames.
- **PauseTime.** It throttles per VOEvent, so carrier lines rate-limit like the stock ones.
- **Missing asset.** An event with no matching VOEvent loaded just returns: count 0, harmless.
- **Arguments are unchecked.** Any int is accepted, but keep a valid enum value so that dbx, wake_vo and their tests
  still validate.

## 5. Probe design: `[debug] vo_probe=1` (`<opfor>/src/dll/voprobe.cpp`, killprobe style)

**Hooks.** Two detours:
- The raise at 0x637770 (a member function with five stack arguments, as in section 2; pops 0x14). Its first six bytes
  are `55 8B EC 83 E4 F0` (push ebp; mov ebp, esp; and esp, -16).
- The matcher at 0x636010 (a member function of the event database with five stack arguments: type, parameters, rows,
  maximum; pops 0x10; returns the matched row count). Its first six bytes are `55 8B EC 83 E4 F8` (push ebp;
  mov ebp, esp; and esp, -8).

**The raise detour logs:**

- The side: the system pointer equal to the value stored at 0x01566B6C gives "S", equal to the value at 0x01571408
  gives "C".
- The type and its name: for a type up to 124, the name pointer in the table entry at 0x01C33688 + 24 × type.
- The return address (the compiler's return-address intrinsic, or the probe framework's caller walk on the type
  argument). This maps to the sites in section 3.
- The inflictor and victim: pointer, id (+0x154), team (+0xA8).
- The position, and the mode.

**The match detour** logs the type and the returned count. This shows whether the level's VO assets have a VOEvent for
that type, on each side. Its database is the system's member at +4.

**Settings:** a 4000-line budget as in killprobe, SEH-guarded reads, and the logger must be thread-safe (both sides
call it).

**One round on Wake, unattended:** capture a flag and lose one, cross 80 % and 20 % tickets, throw a grenade, kill and
die, enter a vehicle, spot something, play the round to its end.

- Every type logged with count > 0 on "C" works today.
- A type logged only on "S" needs an in-game listen check.
- A type never logged becomes a DLL carrier.
