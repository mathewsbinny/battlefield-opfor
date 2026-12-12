# Task notes from the specification (for round TK0)

The reverse engineering and the playtests the suite's specification chapters listed as still to do, moved here in
round KB2 (2026-11-28) and registered as tasks in the suite's task registry (`<suite>/tasks/registry.toml`, KB2), from which
[TASKS.md](TASKS.md) is generated; each task's body points here. Each chapter keeps a
pointer here; the rules named are the chapters' (`<suite>/spec/engine/<chapter>.md`).

**Status:** written (KB2, 2026-11-28). Every item is **queued**; the playtests are **on hold** while in-game tests
are paused (since 2026-11-20).

> Origin: the suite's `spec/engine/` chapters at suite main f7d5afd6: `bot_ai.md` "Reverse engineering still needed" with its play-test plan (commit 55998665), `eras.md` (e27d2afd), `eras_n.md` (dd78207b) and `gamemodes.md` (55998665) "Pending playtests", and the playtest items of the open questions of `squads.md` (e4082a35), `scripting.md` (ffbdf2b7), `settings.md` (2d7139c5) and `vegetation.md` (781c9ad0). Moved into the knowledge base in round KB2 (2026-11-28). The text is unchanged, its headings one level down.

## Bot AI: reverse engineering still needed (`bot_ai.md`)

In priority order (what blocks bfo's bots first), each with how to settle it. Round AIS-rest settled items 2, 7 and
8 statically and most of 3 and 4; round SPG2-rest3 settled the tickets and Rush counters (item 2's open half, most of
3), found the bot object (item 4) and narrowed the fire path (item 8); what stays open needs the game or a deeper read.

1. **The AI input object in a running game** (needs the game; the plan is below). Proves BOT-CTL-2, BOT-CTL-3 and
   BOT-CTL-7 and decides between the two ways of BOT-CTL-4.
2. **Bots in captures and tickets.** Settled statically: captures (BOT-GS-5, round SPG2-rest2) and tickets and Rush
   lives (BOT-GS-6 to BOT-GS-8, round SPG2-rest3: a bot's death costs a ticket or a life, its revive gives it back).
   The play test (steps 8 and 9 below) confirms both.
3. **The M-COM's armed and destroyed state.** The Rush stage is the defenders' life counter +0x9C (BOT-GS-8); the
   M-COM's arming is a `ServerInteractionEntity` (BOT-GS-9) whose armed state and timer were not found, nor any
   reader of `IsHumanAllowed`. Next: the interaction's input side (the soldier's interaction component,
   "ServerWorldInteractionComponent" 0x1421314) and the M-COM blueprint's event graph from `OnInteraction` to
   `onDestroyed`.
4. **The bot's parts.** The bot is found (BOT-RT-6: 0xF4 bytes, constructor 0xE6C0B0, all made up front by the bot
   manager 0xE6C480) and its senses are +0x6C (0xE8E3E0, five sensing tasks); the roles of +0x80, +0x94, +0xA0 - +0xB0
   are not named, nor the target record layout inside the senses (+0xB0 - +0x10B0, BOT-PER-4). The 0xE82D70 object
   (+4 = the bot) that `BehaviourFire`'s score 0xECD970 calls is one of the unnamed parts.
5. **The order and squad runtime beyond `IssueOrder`.** The issue itself (the order entity's vtable slot 52,
   0x5A5490), how a soldier's goal list takes the order's urgency modifiers, the urgency sum and arg-max (AIO-RDY-2,
   BOT-RT-8) and the squad update: read 0x5A5490 and the decision pass 0xE6D8B0's goal loop.
6. **Who sets the seat-entry request** (proxy +0x24, BOT-CTL-8) in DICE's AI, if anything does: a scan for writes of
   the proxy's +0x24 from the AI's code.
7. **The soldier interface's state bits** (BOT-CTL-8, 0x68E620 / 0x68E5E0) and input slot 16's value (0x58E050 ->
   0x6ABC30): name them from the soldier's readers. The soldier interface's slot 2 (0x594290) sets the soldier's
   +0x298 bit 7 (0x68DE30, a replicated flag) unless the interface's lock byte (+8, slot 3 0x57D4D0) is set; 0xE528B0
   unlocks, writes and relocks it.
8. **The combat fire path.** Not found. Round SPG2-rest3 ruled out: input slots 17 / 18 (0x58E090 / 0x58E100 act only
   for a player in a vehicle); any direct AI call of 0x612A00, 0xACC460 or 0xAD1960 (none in 0xE40000 - 0xF30000); a
   register-indexed slot-2 call through a +0xC object (the three in the AI's code, 0xEE7240, 0xEEA410, 0xEEA460, are
   map lookups); and 0xED2130, which reads `EiaFire` back (input slot 12) for the scripted "SSFire" action.
   `BehaviourFire` (vtable 0x014A70A0) has the default update (slot 10 0xEC0C10) and hands everything to an action
   object at its +0x10 (status +0x1C, update +0x20, valid +0x14, stop +0x30) that its creator (0xED2A70, 0x28
   bytes) leaves null: the next read is whoever stores the behaviours' +0x10 (the behaviour start path) and that
   object's update.
   **DC0 static pass (2026-12-02, `AIS-rest2`):**
   - *RE4 (`0xE6C0B0`, `0xE82D70`):* `NoNavigation::spec_bot_constructor` (`0xE6C0B0`) allocates all 11 sub-objects up front (`0xB0`/`0x160`/`0x80`/`0x1C`/`4`/`0x1430`/`0x38`/`0x50`/`0x48`/`0x48`/`0x58`); `Senses::isVisible(Pos)` (`0xE82D70`) reads `[*(this+4)+0x8C]` (the bot's soldier-interface handle) and is called by `0xECD970` (`BehaviourFire::score`) and `0xE50100`.
   - *RE5 (`0x5A5490`, `0xE6D8B0`):* `ServerOrderEntity::IssueOrder` (`0x5A5490`) walks its listener list (`0x013C0800`/`0x013C0820`) and dispatches through `0x599A30`/`0x5A1D60`/`0x547BF0`; `spec_decision_pass` (`0xE6D8B0`, `"DecisionPriorities"`) scores per-bot goals into a 192-entry stack buffer via `0xE5DDD0`/`0xE61BF0`/`0xE61C50`/`0xE67C50`/`0xE680B0`/`0xE6A0F0`/`0xE6D290`/`0xE94AA0`.
   - *RE7 (`0x68E620`, `0x68E5E0`, `0x6ABC30`):* `0x68E620` returns `this + 0x28D` (the 16-bit replicated aim-state word); `0x68E5E0` checks change via `0x7F0710`, writes `*(u16*)(this+0x28D)`, and sets replication dirty bit `0x400` (`0xC1D8D0(0x400)`); `0x6ABC30` (`spec_soldier_s_own_aim`, called by input slot 16 `0x58E050` and `0x58EF90`) reads the aim target via `0x610A20` and writes pitch/yaw through `0x6A6460` (`spec_pitch_on_the_soldier`).
   - *RE8 (`0xEC4FE0`, `0xECAA90`):* `BehaviourFire` slot 5 (`0xEC4FE0`) checks target validity via `[*(this+4)+0x8C]-4` vtable `+0x30` and calls `0xE90F50`; slot 13 (`0xECAA90`, stop) invokes `[*(this+0x10)+0x30]`, increments `0x01890410+4`, and atomically decrements/frees `*(this+0x20)` via `0x41B880`.
   The play test's return addresses (step 2 / step 10) name the runtime site that assigns `+0x10`.
9. **Award listeners and the career save** (PERS-AWD-4, PERS-SCORE-1): **DC0 static pass (2026-12-02):** `spec_kill_scoring` (`0x86C070`, called by `0x86DC90`) increments `"deaths"`, skips AI killers at `0x86C12D`, records `"kills"`/`"Melee Kill"`/`"MarksmanHeadshot"`/`"teamkills"`, and invokes `spec_score_award` (`0x86BE20`) → `spec_score_award_goes` (`0x86A7E0`). Stats finalize (`0x84CB90`) is driven by `0x687EC0` (`spec_s_save`), `0x86FAD0` (round end), and `0x84F2E0`/`0x853AA0`/`0x858560`/`0x858590`; offline career kills reconciliation is implemented in `opfor-host/src/persistence.rs` (`MV0-11`, `merge_career_snapshot`).

#### Play-test plan for item 1 (when in-game tests resume)

One Onslaught round (`ons_mp_002`, Rush, offline, the retired OPFOR DLL with `[debug]` probes), about two minutes, then one
seated-driver check. Each step lists what to log and what settles.

1. **Probe set-up.** Hook, log-only, budget 20,000 lines: 0x586EE0 (slot 2: this, action index, value), 0x586DC0
   (slot 3: this, index, level), 0x586E30 (slot 4: yaw, pitch), 0x586F30 (slot 7: dt), 0x57DCE0 (slot 14), 0x58DF80
   (slot 15: the position), 0x57DD20 (slot 19: argument), 0x58E090 / 0x58E100 (slots 17 / 18), 0x58DAB0 (soldier
   interface slot 20: pose). For each line also log the input object's player id (`[this+0x24]+0x154`) and the
   return address. Keep the AI flag (`player +0xD84`) beside every id.
2. **Passive minute.** Stand still near a bot squad for 60 s, then let one bot see you. Expect: slot 7 once per AI
   time per bot; slot 15 while walking and no slot-3 index 0 / 1 for infantry; slot 4 every frame in combat; slot 2
   index 6 (fire) only from 0xEC8380 / 0xEC83C0 or a site not in BOT-CTL-7 (log its return address: a new site means
   BOT-CTL-7's scan missed it); index 11 (reload) toggling; any index 1, 7, 8, 9 or 10 at all (BOT-CTL-7's inferred
   "never").
3. **Stance.** Wait for a bot to crouch in cover: expect 0x58DAB0 with 1 and no `EiaChangePose`.
4. **Write test.** With `[debug] ai_hold_jump=<player id>` set `EiaJump` (9) on that bot's state (+0x28) through
   0x612A00 right before its slot 7 each frame for 5 s: the bot must jump on the local client. Then the same with
   `EiaThrottle` 1.0: it must walk forward against DICE's move target (shows which wins).
5. **Seated driver.** Load SP_004_B through the offline path (`force_ai`), wait for an AI tank: expect slot 3 with
   indices 3, 2, 0 from 0xE78480 every update and 5 / 4 from 0xE78A50 for its gunner; slots 17 / 18 when it fires.
6. **Scores and names** (BOT-SCO-*, needs MOD-PATCH-1): kill two bots, let a bot kill you. The kill probe
   (`[debug] kill_probe=1`) must show 0x86C070 for all three, a `KillScore` award (0x86BE20) for your kills and none
   for the bot's; the scoreboard shows each bot's row with its soldier's name and 0 score.
7. **Record:** the log lines' counts per (site, action) go into BOT-CTL-7's table as `[data: ...]`, and BOT-CTL-2,
   BOT-CTL-3, BOT-CTL-7 and BOT-SCO-2 move to verified when a test reads the log.
8. **Tickets** (BOT-GS-6, BOT-GS-7; a Conquest level, MOD-PATCH-1 not needed): log 0x681A70 (this, new value) and
   0x684050 (channel, type, message +0x20 / +0x24 and their AI flags). Let a bot die with no capture changing: expect
   one (0x10, 0x11) with the bot as +0x20 and its team's +0x80 one lower; a revive of a bot (if any medic AI revives:
   none expected, BOT-CMB-4) one higher. Hold every flag with bots alone for a minute: the losing counter's +0x80 falls
   by (m x 0.01 + 1) x 10 / 60 a second.
9. **Rush lives and stages** (BOT-GS-8, `ons_mp_002`): log 0x689200 (this, amount), 0x6897D0 (event hash) and the
   defenders' +0x9C. A bot attacker's death: the attackers' +0x84 one lower; an M-COM destroyed: `DestructBase` and
   +0x9C one lower; the last: message 0x46 and `OnTeamLoss` (0x59D3259A). Also log 0x68FA70's class's slots 33 / 34
   (BOT-GS-9) while a human arms an M-COM, to find where the armed state is kept.
10. **Fire** (RE item 8): hook `BehaviourFire`'s slots 5, 10 and 13 (0xEC4FE0, 0xEC0C10, 0xECAA90) and log its
   +0x10's vtable; then that vtable's +0x20 with the return address of every input slot-2 call it makes.

## Eras: pending playtests (`eras.md`)

- ERA-NAT-3: a BFBC2, a Vietnam and a Pacific level in one session, each loading in its own era (icon set, HUD sounds).
- ERA-NAT-4: switching to eras 2 and 3 offline with no session (the menu switches; no sign-in request); era 1 unchanged
  with and without `[patches] vietnam`.
- ERA-NAT-5: the `gameModChange` labels reaching DICE's `BFBC2143` and `BFBC2Beach` frames; no redeem pop-up outside
  era 1.
- ERA-SITE-2: each era's menu music, HUD stings, tips and icons from its own table entry.
- ERA-SITE-3: the stats page, unlock grid and weapon names of an era asset; a miss falling back to BFBC2's weapons.
- ERA-SITE-4: the offline level list filtered by `PACIFIC` and `BC1`.
- ERA-UI-2: the main menu after a level of each era (load-time picks with no `gameModChange`).
- ERA-RISK-3: whether the in-process server's level list drops an era's levels when its +0xB8 string is `BC2`.

## N eras: pending playtests (`eras_n.md`)

- ERA-N-2: a page above 3 written to GameSettings.bin by 0x932CB0 and read back by the patched loader; the setting names
  being the decimal page numbers.
- ERA-N-11: `gotoAndStop` in APT with an unknown label (stays on the current frame?) and with a numeric-looking label.
- ERA-N-12: a fifth era's frames reached by its label in each of the four movies; the load-time picks after a level.
- ERA-N-13: the in-process server's level list with an era tag in +0xB8 (ERA-RISK-3's question).

## Game modes: pending playtests (`gamemodes.md`)

- ERA-MOD-2: after a Vietnam match the main menu comes back in Vietnam's era (music, art); a fresh start is BFBC2.
- ERA-OPF-2: battlefield-opfor in an era session hosting a level of another era (the icon set and HUD sounds).
- ERA-OPF-1: a Pacific level's victory stings and vignettes (Vietnam's today).
- GMD-SW-2: a new ModeID's team / squad behaviour (kind 0) on a Squad-style layer.
- GMD-CAT-1: the menus' mode name for Air Superiority and Onslaught (their own catalogue entries).
- GMD-NEW-2: a mode reusing `conquest` as its ModeID (one catalogue entry with Conquest).

## Squads: a playtest (`squads.md`, open questions)

- Playtests (paused): spawning on a mate prone on a ledge, in a full vehicle, outside the combat area, and twice in
  a row (SQD-PLAY-2).

## Scripting: playtests (`scripting.md`, open questions)

- Answered by round SPG3-rest: the setting and console command entities (SCR-CMD-2), the document server (SCR-DEV-2:
  never made), the unused classes' factories and input events (SCR-EVT-3). Left: the events of the factories
  SCR-EVT-3 did not follow (lights, emitters, meshes, bangers, `WeaponCallback`), five unnamed hashes, the events each
  class raises beyond the few named there, and a playtest of `ChangeSetting` (a level with a game setting entity:
  in-game tests are paused).
- What the debug-menu entities DICE left in the levels do when `IsMenuDevOptsEnabled` is set (a test start with the
  setting forced: in-game tests are paused).

## Settings: a test start (`settings.md`, open questions)

- Round SPG3-rest (2026-11-27, static only) answered the bad values (SET-PARSE-1), `GameSettings.bin`'s layout
  (SET-BIN-1), the generic `-<Object>.<Field>` option (SET-CLI-2: none) and the sliders (INP-SET-2). Left: what
  the renderer does with `SelectedRenderer_None` (an unknown `DxVersion`); what a damaged `.bin` does (a count or a
  length past the file's end: the stream reader's bounds were not traced); both want a test start with copies of
  the files (in-game tests are paused).

## Vegetation: a settings dump and a test start (`vegetation.md`, open questions)

- Answered by round SPG2-rest6: the undergrowth shaders' sway (VEG-UG-10) and `UndergrowthMaxHeight` (VEG-UG-11).
  Still open: the Dx9 programs' sway was counted, not read (the Dx11 ones were); what the engine's default
  `UndergrowthWindSpeed` and `UndergrowthMaxHeight` are (a settings dump in a playtest).
- Whether the engine settings can be set from the command line (SET-CLI-1) and so raise the undergrowth's density
  and reach for every level (VEG-UG-8): a test start (paused).

## Sources
The chapters named above, at suite main f7d5afd6.
