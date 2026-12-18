---
title: Bots
type: reference
audience: developer
status: current
owner: bots
last-reviewed: 2026-12-12
---
# Bots

This page is bfo's bot specification: the rulings bots follow, how they behave in each era and game mode, how the
host connects them to the game, and which tasks track the open work.

How bots behave in general (perception, aim, squads, the commander, learning) is specified engine-neutrally in
nemesis's `BEHAVIOUR_SPEC.md` (in the nemesis repository). This page adds what is specific to bfo and its games.
DICE's own AI (Kynapse, `.hpd` path data, area orders) is covered in [DICE's AI](../explanation/engine/dice-ai.md);
the navigation data in [bot navigation](../explanation/bot-navigation.md).

---

## 1. Rulings

These rulings hold until the project changes them.

### 1.1 Behaviour
- **Never perfect, never omniscient.** Reaction time, aim and tactical skill vary per bot and per
  difficulty, but never reach aimbot accuracy. A bot never knows where an enemy or the player is unless a human in
  its seat could know it, and never sees through walls or opaque cover. Adaptive difficulty only moves skill within
  human-like limits.
- **No lasering through grass.** Bots are hidden by grass and foliage the same way a human is
  (BOT-17, BOT-18).
- **Believable play:** personalities, human-like aim, hearing and investigating, moving like a player,
  using destruction like a player, voice callouts in each era's own soldier voices, learning on every map, and honest
  difficulty (BOT-19 to BOT-26).
- **Advanced techniques:**
  - for v1: probability maps for unseen enemies, team knowledge passed only by voice, attack tokens with first-shot
    fairness, and fire and manoeuvre with overwatch, timing and suppression (BOT-27 to BOT-30);
  - for the medium term: learning from the human's own play, the commander as pacing director, and camouflage and
    lighting in spotting (BOT-31 to BOT-33).
- **The commander is the pacing director.** Each team's commander is simulated in Nemesis; it is not a
  bot or a player character. It paces only its own team and knows only what its team knows (BOT-32).
- **Behaviour depends on the game mode,** not only the objective plan (BOT-34).

### 1.2 Squads, orders and display
See also [decision 0014](../../decisions/0014-bots-coordinate-the-same-in-every-game.md).

- **B1, display in BFBC1 and BF1943 Vanilla.** Two styles, chosen in Setup and in the Hub (BOT-14; `user/commands.ini`):
  - **Faithful** (the default): bots coordinate internally and nothing the original game lacked is shown.
  - **BFBC2-style:** orders, the request wheel and spot markers are shown.

  BF1943+ may use either style. BFBC2 always shows its own UI.
- **B2:** a bot squad leader hands the lead to a human who joins the squad. An `opfor.ini` switch turns this off.
- **B3:** only a squad's own leader can give it orders, as in BFBC2.
- **B4:** release acceptance runs at DICE's full round lengths, plus one shortened smoke pass.
- **B5:** in Air Superiority, spare bots man the carrier's anti-aircraft guns.

### 1.3 Scope
- **Onslaught and the campaigns.** The enemies stay DICE's own AI (Kynapse); Nemesis and the host leave them
  untouched and only observe them. Nemesis bots are only the human's friendly squadmates (ONS-BOT-01 adds the gate:
  today the host drives every AI-flagged player).
- **Seats.** A human may take any seat from a bot, including the driver's (BOT-07).

---

## 2. Behaviour by era and mode

BOT-12 gives each mode its objective model (what to capture, arm, defend or destroy). BOT-34 gives each mode and
its state a behaviour profile: how individual bots and squads play inside that plan. Behaviour that depends on
information obeys each mode's own information rules.

| Mode | Eras | How bots play |
|---|---|---|
| Conquest | BFBC2, BFBC1, BF1943 | Spread over the flags, take undefended flags behind the lines, react to the ticket
bleed. |
| Rush | BFBC2 | Attackers value their limited tickets and push in coordinated waves. Defenders fortify, mine the
approaches, defuse armed M-COMs and fall back to the next base. |
| Squad Rush, Squad Deathmatch | BFBC2 | Small-team survival: careful play, tight squads. In SDM the vehicle is a prize.
|
| Gold Rush | BFBC1 | Rush-style waves, with heavy use of destruction to reach and expose the crates. |
| Air Superiority | BF1943 | Dogfighting; spare bots man the anti-aircraft guns (B5). |
| Onslaught | BFBC2 | Friendly bots stay with the human, revive them and protect the shared lives. Enemies are DICE's AI
(§1.3). |

**Mode state** changes the profile during a match: the last M-COM or very few tickets left make bots more desperate,
and a large lead makes them hold.

**Hardcore (BFBC2)** has no 3D spot markers or minimap cues, so bots get none either. Hearing (BOT-21), probability
maps (BOT-27) and callouts (BOT-28) must not use them there, and the honesty audit (BOT-26) checks this per mode.

**Built (round BOT-MODES).** The host reads the mode and its live state (`mode_state.rs`) and hands Nemesis a mode
state named `era/key` (`bc2/rush`, `vietnam/conquest`, `bc1/rush` for Gold Rush, `pacific/airsuperiority`); Nemesis
picks the profile from it (nemesis BEHAVIOUR_SPEC §10):
- **Conquest** (every era): back-capping quiet enemy flags; the ticket postures of §8.1 of the spec.
- **Rush and Gold Rush:** the attacking team is the side whose lives count down; attackers need more strength
  before an assault and regroup sooner, defenders keep a reserve and stay close to their M-COMs. Bots arm and defuse
  M-COMs themselves (§3.1, objective use).
- **Squad Rush:** 4 v 4, no reserve, tight squads.
- **Squad Deathmatch:** four teams of four, each hunting: the team's reported contacts first, otherwise a sweep of
  search points made from the four team bases. The kill counters give each team's score and the target; a team
  far behind plays more carefully, a team near losing takes more risks.
- **Hardcore:** Nemesis turns spot markers off when the mode state says Hardcore, but the host has found no reader
  for the server's Hardcore setting yet (`Server.IsHardcore` has no reader in the decomp), so it always sends normal
  rules. Follow-up.
- **BFBC1:** the same mode states and profiles; its levels have no causeway bake yet (NAV-CONSOLE-01), so its bots
  move on the Kynapse .hpd path, which the objective use and hunting also steer.

**Fixes from live-train-2 (round BOT-MODES-2).**
- **M-COMs.** The entity iterator the reader used lists an entity type only when the type says so, and the server's
  interaction entities (vtable 0x01423AA8, the M-COMs' arm / defuse use points) do not, so every Rush read 0 of 0.
  This round walked the level's entity ring instead; live it found none either (0-1 nodes), and round BOT-RUSH-1
  replaced it (below).

**M-COM registry (round BOT-RUSH-1).** The host registers every server interaction as the game creates it and drops
it when the game destroys it (`mcom_watch::InteractionRegistry`):
- `GameInteractionEntityData`'s entity factory record (0x01427B88) has its create at 0x01427B90 (0x6FDC20, two stack
  arguments, `ret 8`, the new entity in eax; nothing else in the exe references it), and the entity's scalar deleting
  destructor is the vtable 0x01423AA8 slot 3 (0x01423AB4 -> 0x6A83E0, `ret 4`). The bots DLL points both slots at
  detours that call the original, only when each still holds the original (a log line says whether each is hooked).
  The two sites are listed in `patch_sites_check.rs`'s `PENDING_SUITE`.
- Each entry carries the level's entity owner (the game context +0x04) of its creation, so the reader takes the
  current level's interactions; an entry whose memory no longer holds an interaction is forgotten. A new level drops
  the last level's M-COMs (`McomWatch::set_level`).
- The M-COMs are read every 0.5 s (not only on the commander's replan steps), with each interaction's use values from
  its data: `UseWithinRadius` (+0x90), `UseWithinAngle` (+0x88, degrees), `TestIfOccluded` (+0x94),
  `HoldToInteractTime` (+0xA4), and its forward axis (its transform's row +0x20). The game's use test (0x6A20E0 with
  0x6110B0) wants the soldier of the data's team within the radius of the interaction and its flat facing within
  the angle of the direction to the point one radius ahead on the interaction's forward axis, so the use points carry
  all of them to Nemesis (which stands the bot behind the point on that axis and faces along it).
- Log lines: `bot_mode` `interactions registered` (the level, registered, read, arm, defuse, inserts, removals and
  the first arm interaction's use values) when the counts change; `bot_use` once a second for a bot holding interact
  (the player's +0xC98, the interactable the game's interact step picked for it, 0 = no prompt; +0xD7C, its hold
  time so far; the bot's aim). A bot that holds interact always takes the direct input path.
- **Squad Deathmatch.** MP_006's bases all read one position, so they were taken for flags. In Squad Deathmatch the
  bases are the teams' spawn centres (from the spawn manager) and unowned points become extra search points
  (`search_points` gains `from`).
- **Placeholder route graphs.** A route graph under 200 nodes is a placeholder (the Vietnam levels ship 13-node
  ones), and the bots move on the flat grid instead of standing at spawn (a log line says so). A causeway bake of
  the Vietnam levels is the real fix (follow-up).
- **Posture and overwatch lines.** Each commander posture change is also a `bot_mode` `posture` JSON line; a seated
  bot's overwatch logs a `bot_veh` `overwatch` line with its moves and the reason it stays (`unarmed`,
  `not_driver`, `no_ground`, `waiting`, `no_vantage` and so on). Without a known vehicle leg the overwatch uses the
  host's reading of the vehicle's ground.
- **Seats outside the plan.** A bot the host reports seated while its plan is on foot (MP_004: a crewed helicopter
  the host reads as domain Foot, parked 416 s) gets out once the vehicle has stood still for 15 s, unless its seat
  has a gun (nemesis `LegExecutor`, `off_plan_seats`).
- **Guns on boarding.** A vehicle's guns are read again and logged each time a bot sits down in it.
- **0x00AF82B0.** The character physics guard is back for every era (host-patching, `lf.vo.sp_af82b0_guard`).

---

## 3. How the host drives bots

The bot code (`crates/opfor-bots`, built as `opfor_bots.dll` beside `OPFOREngine.exe`) links nemesis and runs it in
the host's process once per game tick. The host loads the DLL above the game's image and talks to it through one
version-checked table each way (`crates/opfor-bots-abi`); a missing DLL or one from another build is an
`ERROR: bots off` line in the host log, and the game runs without bots.

**Protocol.** The bot code speaks nemesis protocol 0.4 (`nemesis_proto::CURRENT_PROTOCOL_VERSION`; the pinned revs
and the version are asserted in `crates/opfor-bots/src/contract_tests.rs`). 0.4 adds the action flags
`FIRE_COUNTERMEASURE` (16), `GEAR_UP` (17) and `MELEE` (18). The bot code does not emit or read them yet: it tests
each known flag on its own, so bits 16 to 18 map to no game input.

### 3.1 Commanders and squads
- `opfor_nemesis.rs` creates one Nemesis commander per team. It mirrors the game's own squads under them (B2 and B3),
  so the human's squad and the bots' squads share one plan. The host supports teams 1 to 4 (Squad Deathmatch).
- **Joining and leaving (BOT-JOIN-1).** The bots no longer all appear at the first server tick. `team_balance.rs`
  (pure, unit-tested) holds one rule for the fill, a human's switch, a bot leaving and a level change: each team's
  target is its share of humans + `nemesis_bots`, humans first, as even as the level's cap table allows (0x01505054,
  `TeamData.MaxPlayerCount` per team: 16 in Conquest and Rush, 4 in the squad modes; a readable 0 stays 0; the mode's
  roster sizes when the table is unreadable; `bot_teams` 1-4 limits the teams used, and a bot on a team outside them
  leaves first). Bots count against the caps like humans.
  - **Fill.** Nothing joins before the human's engine team is set on this level (`human_engine_team()`); with no
    human seen, the fill starts 60 s after the level was first seen. Then the bots join one at a time, jittered,
    spread over `bot_fill_s` (12 s) but ending 1 s before the start hold ends (3 s at least, so a human placed late
    gets a short fill and no second hold), the most-short team first, so the teams stay within one of each other. BFBC2 has no warm-up phase (BOT-JOIN-RE): the round runs from the level load, and the
    only pre-round element is the level's start hold (`LevelDescription.StartDelayTime`, 15 s: nobody deploys
    before it ends). The hold is counted from the level's first sight by the balance, not from the human's
    placement. The balance starts a new level on a level generation (EXIT-CRASH-FIX-2) that came with a server
    level load (0x574FB0) or freed the bots (quit to the menu and host again): the bots the engine freed leave no
    host state behind and the new level fills again. A generation with every bot still in play keeps the balance's
    level: a stats finalize (`persistence`, hand-over 1) also comes at the human's respawn after a death, and such a
    bump must not restart the start hold mid-round (a `"kind":"generation"` line each, with `new_level`). The fill ends inside it; `bot_join = at_start` joins everyone at once instead.
  - **Join path.** Create (0x575570, local slot 0), name (0x531F00), `EntryInput` (0x623390 / 0x531C20), then the
    engine's own team join 0x56D980(player, team, 1, 1), the human's auto-team path: cap check, DICE's team setter
    0x5485D0 (team events, replication), auto squad. 0x532F60, used until this round, is not a `ServerPlayer` team
    setter and faulted at 0x006D5687 on every bot. A refused join deletes the player again; three in a row pause
    joins for 30 s, doubling to 240 s while refusals go on (a `"kind":"joins_paused"` line; the rest of the fill then
    comes one bot per refill delay); a join resets it. Then
    the scoring join (0x865D70). A persona that left is not used again in the same match, so the roster never counts
    one bot twice.
  - **Leave path.** As DICE's AI unspawn (0x72B520): the release 0x572CB0 (leaves its controllable, releases a
    living soldier), the scoring leave 0x865F60 (the human disconnect's), the manager's delete 0x55BC60, and only
    after a delete that returned, the host's per-bot state purged (every pointer- and pid-keyed map, the agent's
    setup, the squad poller, the nemesis entity through `FrameBatcher::remove_player` at once, roster stats kept for
    the match's end). It runs from another player's update (0x55BC60 adjusts the update loop's index; the player
    being updated never leaves). A faulted release or delete stops leaves on that level and quarantines the bot: it
    is not deleted, never deploys, is skipped by the update hook, and never counts as a human, a seat to take over or
    a balance member that may leave. The human disconnect (0x65BE90) also posts message (0x26, 0x11, player); that
    is the counterpart of the connection's 0x26 join message, which a bot never sends, so it is not posted for bots
    (the scoreboard row's removal is a live check).
    Which bot: a dead one first; else (`bot_remove_alive`, the user's D1) the living one out of a vehicle, not on an
    objective, not in a human's squad, farthest from an enemy, the newest on ties.
  - **Switching teams.** DICE's check (0x56DA60, `Server.AutoBalance` on by default) refuses a switch to a team
    that is not smaller ("The team you try to switch to has too many players", reason 0), a full team (reason 3),
    within 20 s of the last switch, and while a team is at 10 % tickets or less. With `bot_switch_room = headroom`
    (the default until the switch hook, BOT-JOIN-2) the team a switch goes to keeps one slot free (31 bots: 16 v
    15), so the switch passes and the team left behind becomes the one with the free slot, with no kick.
    `make_room` fills every team; the hook will then remove one bot of the target team and refill the old team after
    `bot_refill_delay_s` (3 s). A team over its target loses a bot at once (the user's D1: the switch never waits);
    a team short of its target after the fill gets one after the refill delay.
  - **Deploy timing.** A bot deploys after the start hold (counted from the level's first sight), after its deploy screen (2 s after a mid-round join) and
    15 s after a death (`HumanPlayerEntityData.PlayerKilledDelay`, the human's "YOU CAN SPAWN IN" countdown);
    `bot_start_delay_s`, `bot_respawn_delay_s` change them.
  - **Log lines.** `{"ev":"team_balance","kind":"start"|"join"|"leave",...}` (counts per team, caps, joins, leaves),
    `bot joined player=... team=N engine_team=N squad=N`, `bot left player=... release=Ok(1) scoring_leave=Ok(1)
    delete=Ok(1)`.
  - **Settings** (`[dev]`): `bot_join = dynamic | at_start`, `bot_fill_s = 12`, `bot_refill_delay_s = 3`,
    `bot_remove_alive = true`, `bot_switch_room = headroom | make_room`, `bot_start_delay_s = 15`,
    `bot_respawn_delay_s = 15`. Test aid: `bot_leave_test_s = N` makes one bot of the team with the most players leave
    N s after the fill's start, and again every 60 s, three times (a `"kind":"leave_test"` line each); a level
    generation starts the count again. A leave from the smaller team would open a two-player gap, and DICE's
    `Server.AutoBalance` then moves a dead player (the human, in the first live run) to the short side.
- **M-COMs are armed and defused by bots (BOT-08).** The M-COMs in play (read live, below) are use points: the
  attackers' to arm (2 s hold), the defenders' to defuse an armed one (5 s). One bot per M-COM claims it, walks to it,
  faces it and holds interact (`EIA_INTERACT`) under the game's own use test (since BOT-RUSH-1 with each
  interaction's own radius, angle, hold time and forward axis). The host logs the use board's counts as `bot_mode`
  `use` lines. Attackers cover a planted charge from 18 m short of it until it goes off; the defenders garrison every
  M-COM in play and surge to a planted charge (nemesis, round BOT-RUSH-2).
- Bot leaders receive the commander's ranked objectives; human leaders' orders override them. Objectives that score
  the same (every neutral flag at a Conquest round's start) rank nearest-first from the team's squads, so each side
  takes the flags on its own half first (BOT-39).
- **Each bot's objective is its squad's (BOT-37).** The host gives a bot the objective the team's commander gave its
  squad: the squad's current order (the commander's planned mission, or its human leader's order), else its planned
  mission, else the plan's task for it; a bot outside the game squads takes its squad node's order. The host checks
  every 10 steps and moves a bot when its squad's objective moves. Only a bot with no plan yet (just spawned, no
  squad, no objectives) gets the fallback: the nearest flag its team does not hold, or the nearest M-COM in play,
  spread over the three nearest.
- **Live match state (BOT-37).** On each commander replan the host reads every flag's owner (capture point owner +0x94
  while its captured flag +0xAC is set; type object 0x01BF3478), so captures and losses reach the plan. Rush's M-COMs
  are read from their arm and defuse interactions (`ServerInteractionEntity`, type object 0x01BF2668;
  `InteractionEntityType` data +0xAC, `TeamId` data +0xA0; enabled bit +0x26 bit 3). The level's event graph switches
  the pair: arming enables the defuse and disables the arm, defusing the reverse, the M-COM's destruction disables both,
  and its stage's start enables the arm. So an M-COM is in play while either is enabled, armed while only the defuse is,
  and destroyed once both are off after it was in play. The commander gets the charges (`ChargeState::Armed` /
  `Destroyed`) in its mode state; only M-COMs in play are objectives, and Rush's two capture points (the bases) never
  are. All of it is on every player's HUD: the markers of the M-COMs in play, a planted charge's blinking marker and
  voice-over to both teams, the minimap's flag colours. The commander still knows of enemies only what its own team
  reported.
- **Owner changes only (BOT-41).** The host tells Nemesis a flag's owner only when it changes: Nemesis takes each
  report as a change and clears every squad's order, so re-sending every owner each step would defeat the 20 s order
  hysteresis.
- **Commitment (BOT-42).** The commander's nearest-unit allocation would move a squad whenever two objectives'
  scores crossed, so Nemesis keeps a
  squad on its way to its objective (not yet within 30 m, for up to 120 s) unless the new one scores at least 25%
  higher or the current one is gone; captures, losses and urgent orders still move it at once (nemesis
  BEHAVIOUR_SPEC §8.1, scenario test `phase13_game_squads`).
- **Urgent-defence hold (BOT-16).** The commander's reserve commit to a threatened own flag is urgent and skips the
  hysteresis; as the threat flickers, the ordinary re-plan would take the squad away again. Nemesis holds an urgent
  defend order for
  45 s after the last tick it was still urgent (`GameSquadConfig::urgent_hold_s`; BEHAVIOUR_SPEC §8.1).
- **Orders, spots and requests in the game (BOT-11, round BOT-11-14; `bot_squads.rs`).**
  - A bot leader's order goes through the server's own order handler 0x659400, the path a human's order takes: the
    bot as sender, no spot targets, the flag or M-COM as target. The server does not check that the sender leads
    the squad, so the host does (B3): it places an order only for a polled bot that the game shows leading that
    squad, on its zone's target object. `bot_cmd` `order` lines say `placed` and `why` (`display`, `not_leader`,
    `human`, `no_target`, `call_failed`).
  - Reading orders: a member's `+0xB8C` points at a weak-reference cell whose word is the target object plus 4, so
    the host resolves `*(*(+0xB8C)) - 4` (it read the word itself until this round, so a human's order never
    resolved to a zone).
  - A bot's spot is 0x6B6A10 (kind 2, active) on the enemy's controllables (player vtable +0x2C, +0x30), as the
    handler does for a human's spot; only across teams, at most one per bot every 3 s, never on Hardcore. Spots the
    game shows (a controllable's `+0x44` kind 1 or 2 with `+0xB0` seconds left; spotter at `+0xAC`) go back to
    Nemesis for the spotter's team, so a human's spot helps the bots exactly as it helps players.
  - Requests and claims ("let me heal") are logged (`bot_cmd` `request` / `ack`) but not voiced: the request
    message is client-side (BOT-RE2 R2), so voicing them needs a hook site in the suite's patch-site table first.
- **Display (BOT-14).** `user/commands.ini` (`[commands] bfbc1 = faithful | bfbc2`, `bf1943 = ...`), written by
  Setup (on Install and Repair) and the Hub's settings page, read by the host at start. The host turns it into a
  command profile per era:

  | Era | Faithful (default) | BFBC2-style |
  |---|---|---|
  | BFBC2, Vietnam | everything (their own UI; no choice) | everything |
  | BFBC1 | nothing: no game orders, no spots, the bots' spot input not pressed | orders, spots, requests |
  | BF1943 Vanilla | nothing, as BFBC1 (user ruling 2026-12-07; before: orders and spots placed in the game) | orders, spots, requests |

  In Faithful the bots' orders, spots and requests still reach nemesis (`bot_cmd` lines with `shown false`), so
  they coordinate at the same quality in every era. Nemesis runs the same either way; the sim test `the_bots_act_the_same_whether_their_orders_are_shown_or_not`
  proves equal state hashes with and without the orders shown. A human's own spot / order input in BFBC1 Faithful
  is not blocked yet (it needs a client-side hook).

### 3.2 Perception inputs (BOT-17, BOT-18)
- **Concealment grid.** Built per level from causeway's data plus the level's ground cover (from its `Visual.res`)
  and foliage volumes.
- **Grass setting.** Bots assume the same grass draw distance as the human: by default the human's `settings.ini`
  `[Graphics] Undergrowth`, or `[dev] bot_grass` (`low`, `medium`, `high`, `enhanced`, or a view-distance scale).
  Hiding then works the same in both directions.
- **Live cues read from the game:** each soldier's stance, whether they are firing, and whether they are spotted.
  These feed Nemesis's detection meter.
- **Awareness and the fire gate (BOT-17 / BOT-18, nemesis ROADMAP 11.3 / 11.4).** A contact's awareness runs
  0.0 -> 1.0. Sight alone reaches 1.0: crouched and prone targets fill the meter slower, moving, sprinting and
  firing ones faster, never faster than the 0.1 s reaction. Hearing gives at most 0.75 and a rough place (15% of
  the distance off, 25 m at most), being hit the same, a teammate's callout at most 0.60. A bot fires only at a
  contact in live sight at 1.0: never at a remembered, heard, hit-by or called-out one, and a squad's suppress order
  no longer fires blind at the area. With `[dev] bot_combat_log` the host checks it live: each `bot_combat` line
  carries the threat's `threat_aw` / `threat_src` and the bot's `fire_ticks` / `blind_fire` (cumulative;
  `blind_fire` must stay 0; the threat is the contact the bot fights, its target choice, which need not be the
  perception's top threat: BOT-BLINDFIRE), and each new sighting writes a `bot_aware` line (`dist_m`, `conc`, `stance`,
  `human`, `fill_s`; at most 6,000 a session).
- **Sight (BOT-38).** A bot sees up to 120 m, in the direction it last aimed or moved; the line to the target's head
  must be clear of the level's terrain and buildings (causeway's TACT layer through `NavWorld::visible`). The meter
  still fills more slowly with distance and off the view centre. On a level without a causeway bake (BFBC1, BF1943 and
  the other console levels; §3.4) the line is checked against the ground of the level's HPD route graph instead, sampled
  every 4 m: hills and ridges block it, walls and buildings do not yet (BOT-39).
- **Hands (BOT-38).** A gadget a bot asks for (ammo box, medkit, repair tool) is taken out, used once and put away
  (`EiaSwitchPrimaryWeapon`), then not again for 20 s; a bot with an enemy to shoot keeps its gun out.
- **Bot updates and the bot lock (BOT-40).** Every bot gets its input in the server's player update, which takes
  the bot state only if it is free (it never waits). The server's update also observes the human, so the client's
  input hook stands in only when no server player update has run for a second: stepping Nemesis on the client's
  thread would hold the bot state while the server updates the bots, and a bot whose update finds it taken gets no
  input for that frame. The combat log writes a `bot_lock` line (updates that found the
  state taken, by holder; the longest Nemesis step) every period.
- **Weapons from the game (BOT-40).** Each bot's weapon slots are read from its soldier (slot vector +0x2B8/+0x2BC,
  slot in hand at the weapons component +0x2B4 then +0x14C; per slot the firing state at +0x10: rounds in the
  magazine +0x7C, reserve +0x80, capacity override +0x98, unlimited bit +0xA8 bit 3, firing data +0xC with capacity
  +0x14 and magazine count +0x10). Nemesis fires and reloads by the game's magazine (§5 of its spec): it reloads an
  empty magazine, holds fire with a dry weapon, tops up a part-empty one with no enemy in sight, and does not spend
  limited ammunition past 75 m. A bot whose primary is dry and whose sidearm is loaded draws the sidearm through
  the soldier's slot select (0x0068E1C0, slot 1); it goes back to the primary when that is loaded and it is not
  fighting (at most one switch per 1.5 s). `EiaSwitchPrimaryWeapon` cannot do this: from a dry primary it went to
  a gadget slot.
- **Primary weapon (BOT-42).** A human's deploy screen sends the chosen weapons' asset ids into the player's selection
  (`ServerPlayer` +0xD88, through 0x6590F0); the game applies it at spawn (0x706AF0). Nothing sends a bot's choice, so
  without the host a bot would spawn with an unlock (the Saiga-12 or USAS-12, 6 rounds x 6 magazines) instead of its
  kit's default. The host sets each bot's selection to its kit's default primary (`Weapons[0]`, kit data: count +0x1B8,
  elements at *(+0x1C0)) before it spawns; `SPAWNED` lines name it (`primary=... set=true`) and the combat log writes
  one `bot_primary` line per life (the weapon's id and name, and whether it is the kit default). Not yet live-proven.
- **The variant pass (BOT-43).** The selection alone is not enough. After the selection is applied (0x706AF0) the
  soldier's set-player (0x6C0FD0; it writes the player to soldier+0x220 first, so the soldier always has an unlock
  owner) calls 0x6BD480, its only caller. That pass places every `WeaponUnlock` that is neither selectable nor bundled
  with a selectable (+9 / +8 both 0) when 0x6C97D0 says the player owns it: a null `Persistence` or `WeaponType` 0
  always counts as owned, otherwise bit `BitIndex` (+0x4C) of the player's unlock bits (word pointer +0x16C, count
  +0x174). The host grants every player all progression by default, bots included, so the pass would place variant
  unlocks such as the USAS-12 Slug over the kit's default. The host hooks 0x6BD480 and skips it for bot players only
  (`loadout::BotPlayers`, a lock-free set); humans keep it. `bot_variant` lines log the first runs and skips with the
  player's unlock-bit count. No weapon is swapped after spawn: a post-spawn swap crashed at eip 0x7EF0F0 (from 0x785DAD)
  after a vehicle entry.
- **The spawn gate (EXIT-CRASH-FIX).** A bot spawned before the local human has joined a team faults inside the
  soldier constructor (0x0072D910 -> 0x0072C930 -> 0x0071DD00 -> 0x006C4040); the host's SEH guard unwound it, the
  log said `SpawnRefused`, and the half-built `ServerSoldierEntity` stayed in the level until its destructor faulted
  at 0x006C4802 at quit (EXIT-CRASH-RE: every bot session with refusals in its first wave, every era). The bots now
  wait until the human's `ServerPlayer` +0xA8 (the engine's team, not the requested team at +0x140) is non-zero.
  - **Per level (EXIT-CRASH-FIX-2).** The gate is keyed by a level generation (`opfor_nemesis::level_generation`),
    bumped by the bots' detour on the server's level load 0x00574FB0 (LOAD-PH-2, one call per level load, before the
    level's entities; it runs on the engine's `ServerLoad` thread, 0x0086B8AA -> 0x00517BD0 with proc 0x0085FAE0, or
    inline from 0x0086B8E4, so its body is atomics and the log queue only) and by every multiplayer round end
    (`on_mp_round_finalize`): whether a round restart reloads the level through 0x00574FB0 is not established (no
    spec rule or DC0 path found), so both cases close the gate (a reload after a round end just bumps once more). If
    the detour fails to install, an `ERROR` line says so and a change of the non-zero spawn holder bumps the generation
    instead (`bot_squads::HolderFallback`, EXIT-CRASH-FIX's key; never weaker than before). It was the spawn holder
    pointer alone, which a 0 read could reset (reopening a halted level) and an address reuse could carry into the
    next level. While the spawn holder reads 0 the gate waits and changes nothing.
  - **A fresh join on this level.** The human's +0xA8 is kept with the generation it was read on
    (`bot_squads::pack_human_team`), and per-level flags record what was seen on this level
    (`bot_squads::observe_human`). The gate opens only on a fresh join seen on this level: +0xA8 going 0 -> non-zero,
    the human's soldier going not alive -> alive with a team, or a different soldier (vtable + 0x30, kept per level by
    `bot_squads::observe_soldier`) alive with a team (a restart that swaps the soldier within one update). A team the
    engine kept from the last level (or the last round) does not open it by itself.
  - **Alive with a team, no join edge (EXIT-CRASH-FIX-2b, -2c).** If every read on a level is "alive with a team" (a
    finalize that is not a round end, or one that arrives after the next deploy), no edge is ever seen; the gate then
    opens after 25 s of "alive with a team" on a generation shown live (`bot_squads::SPAWN_GATE_ALIVE_S`), with its
    own log line. "Alive" alone proves nothing on a new generation (the end-of-round screen after a round-end bump,
    or the last level's soldier still updated during a load), so the clock runs only while
    `bot_squads::alive_clock_ready` holds, ALL of: the spawn holder is non-zero and differs from the one read at the
    bump (`bot_squads::GenStart`; a round end restarted in place never shows this); the human's soldier differs from
    the one at the bump, or the bump was the level load itself and the human was read not alive since. The clock is
    sampled at the gate's decisions (the 15-tick re-asks), not at every read: a decision that sees the human not
    alive with a team, not ready, with no read, or a 0 holder starts the 25 s again. A human on the deploy screen
    (not alive) never opens the gate this way. The gate prefers waiting to opening early: if it is still closed
    120 s into a level with the human seen (`bot_squads::SPAWN_GATE_STUCK_S`), one `WARNING: the bot spawn gate is
    still closed ...` line per level says so, so a live run sees a stuck gate.
  - **One human (EXIT-CRASH-FIX-2c F2).** The gate assumes one local human: the first non-AI player outside the bot
    set on a generation. Another such player restarts the soldier record (never a "new soldier" edge), so two
    players alternating cannot fake a join; their teams still feed the same team word, as before.
  - **Timeout.** 60 s (`bot_squads::SPAWN_GATE_TIMEOUT_S`), and only while no human `ServerPlayer` has been seen on
    the level (a session with no human, a future dedicated mode, needs its own signal). A human seen without a fresh
    join (the post-load "press to continue" screen, alt-tab, a slow menu, a kept team) keeps the gate closed for as
    long as it takes.
  - **Round-end hook.** The round-end bump comes from the host's stats-commit vtable detour, installed once a stats
    listener exists; its line says so (`persist: hooked stats commit ... bump the bot spawn gate's level generation`).
    If a multiplayer level runs 120 s with no hook, `persist: WARNING: no stats commit hook ...` is logged once per
    session.
  - **Log lines.** `server level load #N (0x00574FB0): ...` at each server level load, and `level generation #N (round
    end | holder fallback ..., no level load): ...` for the other bumps (acceptance counts level loads by the first);
    `bot spawn waits for the human's team join (level #N, ...)` once, `bot spawn still waits ... (..., human team T
    carried over, no fresh join yet | ..., human seen: no timeout | no human seen yet, waited S s)` every 30 s, then
    `bot spawn gate open: the human joined team T (level #N, waited S s)`, `... the human has been alive on team T for
    25 s with no join edge seen (...)` or `... timeout, no human ServerPlayer seen ...`. The gate is asked only when
    a dead bot's 90-tick respawn cooldown is due; a closed gate re-asks after 15 ticks (about 0.5 s) without costing
    the bot a whole cooldown.
  - **A faulted spawn.** Logged as `spawn skipped ...: SpawnFaulted (fault at 0x........ code 0x........; ...)` every
    time ("inside the spawn call" is a static atomic depth around 0x0072D910, compared with the depth before the
    guarded body, so it survives the fault and a nested spawn neither clears nor fakes the outer mark), and it
    stops every bot spawn on that level (`bot spawns stopped on this level: ...`), not only that bot's: the fault
    means the level is not ready for bot spawns and a half-built soldier is already in it, so each further spawn
    risks another. Acceptance counts any SpawnFaulted as a failure. The destructor's two faulting reads are guarded
    in every era as seatbelts
  ([`lf.vo.sp_af82b0_guard`, `lf.vo.sp_6c47fc_guard`](host-patches/levelfix-vo.md#lf-vo-sp_6c47fc_guard)); their
  exit hit counts must be 0.
- **The level hold (STALE-PTR-2).** From a level's teardown until a new level has loaded and is live, no squad order,
  target scan, bot spawn, join, leave, name check or capture-point discovery reaches the game
  (`bot_squads::LevelHold`; MERGE-RES F1: an order in that window faulted in the order handler 0x659400 on the dying
  level's capture point).
  - **Teardown.** The bots DLL detours the server level destructor 0x570CF0. It is the only path: its one caller is
    the scalar-deleting destructor 0x574F90, which only the server level's vtable 0x01418700 references. The detour
    holds at the entry, before any member is freed, on whatever thread runs it (the server thread at a round end,
    the main thread at a quit to the menu). It then waits, bounded at 64 sleeps of 1 ms (about 1 s at worst), for
    the bots' game-call section of a server player update that was under way on another thread when the teardown
    began; a section that begins later sees the hold, so the next player's update does not extend the wait. The
    section covers the whole of the player update's game calls: the hold's own tick, squad orders and scans, team
    balance joins and leaves, spawns, name checks, soldier and seat reads, the seat takeover and capture-point
    discovery. Each checks the hold inside it. The site is listed in `patch_sites_check.rs`'s `PENDING_SUITE`.
  - **Lift.** The server level load 0x574FB0 detour now also sees the load return (it calls the original with the
    same five arguments). The hold is keyed by the level object, not by the order of events: with threaded loading
    the next level's load can enter before the old level's destructor. It lifts once the last returned load's level
    object was not torn down, is the server's live level (the server object's +0x9C), and its generation is shown
    live: the human's join (or the alive clock), or the spawn gate opening. While held, only the hold's own tick asks
    the gate (at most every 0.1 s), and only after that load, so a session with no human opens it on the timeout
    counted from the load. A load that fails while the server keeps its old level never lifts the hold: it lasts
    until the next load returns, with the 30 s reminder in the log. BFBC2 drops to the menu on a failed load, so
    this is not expected in play.
  - **RoundOver and boot.** The round-over handler holds before the round-end bump, until that bump's generation is
    live; a teardown after it holds on its own terms. With both detours in, the menu before the first level is held
    like a reload. Without both, only round-over holds.
  - **Log lines.** These are JSON. All hold state is atomic. There are no escapes; the only bound is the teardown's
    wait, about 1 s:
    - `{"ev":"level_hold","kind":"held","cause":"teardown|round_over",...}` when a hold starts. The teardown line
      carries the level object, the game context's owner, the level's own +0x84, the thread and the wait.
    - `"kind":"still_held"` every 30 s while held.
    - `"kind":"lifted"` when the hold lifts.
    - `{"ev":"level_load","kind":"done",...}` at each load's return.
    - `{"ev":"level_live","generation":N,...}` once per generation, the marker live plans wait on.
- **Ammunition from the fallen (BOT-42, BF1943).** BF1943's own data gives primaries and pistols endless reserves
  (`NumberOfMagazines` -1) and refills its gadgets by itself; on that data no bot runs dry. The installed BF1943 carries
  BFBC2-convention magazines (Garand 8 x 6, Thompson 30 x 4, pistols 7 x 4) and its kits drop a bag at death that
  refills a soldier who walks over it (`HasAutomaticAmmoPickup`, 2.5 m, 45 s). Riflemen and the Japanese kits have no
  sidearm. A BF1943 bot with every firearm dry walks to the nearest fresh bag (under 45 s old, within 60 m) of a death
  it was within 40 m of, stands on it for 1.5 s, and gives a bag up after 20 s; it never knows of bags it could not have
  seen or heard (`scavenge.rs`, `bot_scavenge` lines). Other eras' bags refill nothing by walking (spec ANIM-KIT-3), so
  this runs on BF1943 only.
- **Aim (BOT-40).** Bots raise their sights (`EiaZoom`) past 12 m and fire 0.3 s after; they aim from their eye at the
  target's body by its posture, and lead at bullet speed.
- **Human-like aim (BOT-20).** Nemesis's aimer (its BEHAVIOUR_SPEC §5): a reaction of at least 200 ms before the aim
  moves and again from full awareness to the first shot, a flick that misses by a share of its turn and settles, a
  lag in following a moving target, lead with error, a sway that never vanishes, recoil only partly taken out,
  a flinch when hit, wider opening shots, bursts by range. Each bot's traits are its own inside its difficulty's
  band and inside the human caps; adaptive difficulty (`bot_roster` form and momentum) moves skill only inside them.
  All of it is Nemesis tuning, not DICE data. The host still writes the aim the bot asks for; the game's own recoil
  on that aim is not read yet (the kick per round is Nemesis's 0.012 rad until a host reads the weapon's own).
- **Moving like a player (BOT-22).** Nemesis's `MoveStyle` (BEHAVIOUR_SPEC §6): strafes and stops in a fight within
  45 m, backing off when hurt, crouching when stopped at range or under suppression (no prone: none of OPFOR's games
  has one), sprinting between cover and on long walks with nothing in sight (`EiaSprint`), and a move direction that
  turns like a stick. The host turns the move direction into throttle and strafe in the aim's frame (BOT-MOVE1), so
  a strafe is the game's own strafe input, and the crouch goes through the pose button (`pose_ctl`).
- **Aim and movement audit (BOT-20 / BOT-22; `aim_audit.rs`).** With `[dev] bot_combat_log` the host writes a
  cumulative `bot_aimstat` line every six log periods, measured from the commands against the true positions it
  reads (never shown to a bot): engagements and those hit, reaction (`react_ms` p10 / p50 / p90, full awareness to
  the first fire command), time to first hit (`ttfh_s`, to the first hit `shot_stats` credits the bot on that
  target), aim error at the first shot and on every firing step (degrees: quantiles and a histogram with edges 1, 2,
  4, 8, 16), aim `snaps` (steps on foot turning faster than the cap; must be 0) and `max_turn_dps`, and movement:
  steps on foot, moving, in fights, strafing, sprinting, crouched, stance changes and move-direction snaps (more
  than 90 degrees in one step).

### 3.3 Vehicles (BOT-07)
- Bots board natively first and choose a seat while respecting the per-seat AI restrictions; stationary guns are
  claimed, manned and left.
- A human may take any seat (§1.3); the bot moves to another seat or gets out.
- A bot far from its objective asks for a ride, and a friendly driver answers it.
- A vehicle that moves less than 5 m in 15 s gets its bots out (a passenger seat nobody drives, a driver stuck on
  something); they walk for 60 s before planning with vehicles again (BOT-38).
- **Turret aim (BOT-16).** DICE's turret control (0xE78A50) reads AI action 5 (`EiaRoll`) for traverse and
  action 4 (`EiaPitch`) for elevation, not `EiaYaw`. The host finds the seat's rotors (`ChildRotationBodyData`:
  `RotationInput` +0x38, `RotationAxis` +0x1C) among the seat component's ancestors in the vehicle's component
  block (count byte +0xE; record i at block+(i+1)*0x10, parent byte +0xD; transforms after the records), reads
  the rotor's world transform, and closes the loop on the gun's real yaw and pitch (`turret.rs`). A seat aims the
  shallowest traverse rotor in its own subtree: the first ancestor below the vehicle's root holding one (MP_005's
  tank: the gunner's seat 26 sits under plain child 25 of the main turret 23, beside its own ring 27 with elevation
  28). The driver's seat without one lays the shallowest traverse rotor no other seat owns (the tank's main gun);
  other seats without one aim nothing. Each axis learns its input's sign from the gun's own motion against the
  direction it asked for (two contrary 10-tick windows flip it); learning from the error alone is unstable, because
  a moving aim grows the error whatever the gun does. A rotor driven hard that stands still for six
  windows tries the other sign (an elevation that had learnt the wrong sign on a moving hull sat at its stop,
  where no motion could teach it back; unit-tested, not yet live-proven). A gunner fires only within
  0.08 rad of its aim. Aim error stays BOT-20's: no aim help. A seated bot with nothing to fight sweeps its view
  (nemesis `Aimer::sweep`, 0.5 rad/s).
- **Seat refusals (BOT-16).** vt+0x104 (0x6A75D0) refuses a seat through 0x697CF0 (seat index, destroyed, team,
  occupant, remote claims, `AIData.ForbiddenForHuman` (+0x24, applied to every non-AI player, our bots
  included), lock mode +0xA0 with `EntryClass` +0xB8) and then its own tests (flags +0x26 bit 3, seat +0x110 /
  +0x111, entry block +0xE0, and `MaxPlayersInVehicle` at vehicle data +0x20C counted against occupied seats).
  The host names each refusal by these tests (`bot_seats::refusal_reason`, `bot_seat` lines), marks
  `ForbiddenForHuman` seats closed to bots, and marks a vehicle's free seats taken once it holds its
  `MaxPlayersInVehicle`, so no bot walks to a seat the game will refuse.
- **Humans first (BOT-16).** A human on foot closing on a vehicle of their team (or nobody's) within 35 m, or
  standing within 6 m of it, holds that vehicle for 6 s after they stop closing: its first free seat a human may
  take reads taken to the planner, so no bot boards the seat the human is walking to (`bot_seats::HumanIntent`,
  `bot_veh` `human_hold` lines). Taking a seat a bot already holds is BOT-07's takeover and needs the user's
  decision for the rest of its rules (skipped in BOT-16).
- **Seated sight (BOT-45).** causeway's sight field holds the solid a vehicle sits in (its own hull, a gun nest, crushed
  cover), so a sight line from a seat can be blocked at 0 m. The host hands each seated bot's eye to nemesis
  (`SeatEye`): the seat's gun (the rig's elevation rotor origin, 0.4 m up, facing the gun's yaw, so the view cone turns
  with the turret), else 1.8 m over the vehicle's origin, or 1.2 m over a passenger who keeps his own weapon (`bot_veh`
  `eye` lines). Nemesis starts a seated ray where it leaves that solid (within 4 m) and ends a ray to a seated target
  where it enters its hull; solid after open air still blocks.
- **Vehicle value (BOT-45).** By time alone, bots would walk whenever walking was a few seconds faster. causeway's
  `MmOptions::class_time_permille` counts time aboard at a share of walking time: heavy vehicles (tanks, APCs) 600,
  light vehicles and boats 800, helicopters 900 (`causeway_nav::vehicle_values`); the saving grows with the distance
  driven, so far objectives favour vehicles. Plans still report true times.
- **Seated aim.** nemesis aims a seated agent from its seat eye, and a crew that stops to fight is exempt from the
  15 s stall rule.
- **Seated fire (BOT-45b).** In BOT-45's 30 min run 1 of 1,029 turret samples asked for fire. In a seat the host
  read no weapon in the bot's hands, and nemesis kept the rifle's last reading: the shots it counted in the seat
  emptied that magazine, and nothing refilled it. Nemesis now drops a reading the host no longer gives, and the host
  reads the seat's own guns (`vehicle_weapons`): the `ServerWeaponComponent`s (getType 0x68C610) in the vehicle's
  component block. Each gun belongs to the nearest seat above it (one of that seat's aim rotors, else the seat's own
  component). The first gun on `EiaFire` gives the bot its magazine (a tank's main gun reads one round). A gun on
  `EiaAltFire` (a coaxial gun) is pressed with the main trigger, because each gun reads its own input. Each gun's
  firing state flips bit 0x10000 at `+0xA0` on every shot it fires, and the host counts those flips per gun
  (`bot_veh` `shot` lines; a lower bound, since two shots between reads count as one). `bot_veh` `guns` lines list
  each vehicle's guns, seats and inputs once. The aim still comes from nemesis with its own errors, and a turret
  fires only near that aim.
- **Gunner's seats and riders (BOT-45b).** The `.cwscene` spawners mark every seat after the driver's as a
  passenger seat, so causeway's ride order filled a passenger seat first. A seat with a gun of its own is now made a
  gunner's seat (`NavHandle::set_gunner_seats`, `bot_veh` `gunner_seats`), and causeway's ride order takes a
  gunner's seat first. A ride plan holds only while the driver's seat is taken or held for a coming driver
  (causeway `Replan::NoDriver`). A rider waits up to 45 s for its driver (nemesis `rider_wait_ticks`; pass 1's
  riders left after about 15 s). An armed rider stays while a teammate drives.
- **Parked crews (BOT-45b).** An armed crew keeps its seat at the end of a drive. Its driver, stopped with no
  target in sight for 45 s, picks a vantage point near its objective and drives there (nemesis `Overwatch`). The
  candidates are the level's machine-gun perches and two rings of points (35 m and 70 m), snapped to the vehicle's
  ground. Each scores by how much of the objective it overlooks from the gun's height, less its exposure and
  distance. Points tried lately are skipped. The choice uses only level data and the bot's own objective, never
  where an enemy is.
- **Team need (BOT-45b).** Each vehicle's value is refreshed once a second (`causeway_nav::team_need_values`). An
  armed vehicle nobody drives loses up to 250 per mille, scaled by the share of its team's armour that stands
  empty. A crewed vehicle with an empty gun seat loses 150. Unarmed and full vehicles keep their class value
  (`bot_veh` `need` lines when the values change).
- **Flying and sailing (BOT-15).** A bot in the driver's seat of a helicopter, plane or boat is flown by Nemesis's
  pilot (`flight.rs`; its rules are in Nemesis's BEHAVIOUR_SPEC §12). The host feeds it only through the occupant
  input path, as a pad would; it never writes to the vehicle.
  - Each tick `craft_step` reads the vehicle's matrix and its speed from two samples, and the seat count (cached
    for 1 s), and hands Nemesis a `CraftState` (`craft.rs`). A seated pilot's domain is the vehicle's (rotary air,
    fixed-wing air or naval), so its axes go through that domain's controller: a helicopter's collective on
    `EiaThrottle` (0), yaw 4, pitch 5, roll 6; a plane's throttle 0, yaw 4, pitch 5, roll 6, brake 2; a boat's
    throttle 0, brake 2, steer on yaw 4. A plane's gear goes on EIA 36 (held, as BF43-RE-01 found) and its bombs on
    `EiaFireCountermeasure` (11). The turret rig is skipped for an air pilot's seat, whose rotors share
    `EiaRoll`/`EiaPitch` with flight.
  - **LCVP release.** A bot driving a BF1943 landing craft still in its cradle asks the host for the cradle release
    a human's throttle gets (`HostServices::request_lcvp_release`, ABI 2). The host's request slot is now a queue
    of up to 8 releases; the boat spawner's update detour claims the one within 4 m of it and drops any older than
    2 s, so a bot's request and a human's never overwrite each other.
  - Causeway's air fields give the pilot its floor (`NavWorld::air_floor`, the highest solid under a point); a level
    with no bake has none, and the pilot keeps its clearance over the height it took off from. Levels with no
    causeway bake (BFBC1 today) give bots no vehicle plans, so no bot flies or sails there yet.
  - **Log.** `bot_air` lines (always on while a bot pilots): `takeoff`, `landed`, `release`, `beached`, `lcvp_release`
    and a `tick` every 2 s with phase, height over the floor, speed, attitude, axes, crew and airborne seconds.
  - **Left over:** plane landing, vehicle health for bail-out, the collective's sign (only pitch, roll and yaw are
    learnt), and all tunings are estimates until the live train.
- **Coaxial / roof MG switch: left over.** No cheap RE result showed that a seat switches between guns on one
  input (`EiaSwitchPrimaryWeapon` 7). Guns on their own inputs are pressed together as described above.
- **Open:** kills from vehicle seats and seats 2 and 3 are not yet seen live; a level without a causeway bake
  (Harbour, the other console levels) gives its bots no vehicle plans.

### 3.4 Navigation
- Paths come from causeway's navmesh through Nemesis's `NavWorld`. Grass (BOT-18) and destruction state feed it
  ([bot navigation](../explanation/bot-navigation.md)).
- **Levels without a causeway bake (BOT-39).** Only a few BFBC2 levels have a `.cwnav` yet; every console-era level
  (BFBC1, BF1943) falls back to the level's DICE HPD route graph. The host hands Nemesis a
  `NavWorld` over the infantry graph (`hpd_world.rs`): it snaps the bot (40 m) and the goal (60 m) to graph nodes near
  their height, runs A* priced by the cost overlay, and, where the graph is split by water (Wake's two carrier decks
  are 170–180 m from the island), plans walk–swim–walk legs through the closest node pair of the two parts (at most
  300 m of water, only from a smaller part towards a larger one, never back onto a deck). A soldier whose nearest node
  is more than 6 m above it (in the sea at a deck's side) is planned as a swimmer, to a node it can climb onto. Bots
  off a deck fall into the sea; the fall watch (BOT-38) opens chutes on the higher drops. Boats and other vehicles
  there wait for causeway bakes of those levels.
- A capture point no foot path joins to any other point is nobody's objective (BOT-38; for example MP_005's two
  base flags). The central fallback objective is seeded only after three
  discoveries found no capture point.
- **Falls (BOT-38).** A bot falling faster than 9 m/s for 0.3 s holds its parachute key (`EiaToggleParachute`):
  MP_012GR's attacker spawn is about 105 m up.
- **Combat area (BOT-38).** Rush moves each side's combat area as bases fall; the game kills a player who stays
  outside it past its countdown, scored as a suicide. The host reads each combat area's list of players outside it
  and walks a bot on it back towards its own base (else to where it last stood inside); its team's objective there
  is held back to that point until the area moves (`[dev] bot_area_guard`, on by default). Only a bot that has landed
  (sinking under 1 m/s for 1 s) sets that point (FIX-T7-BOTS: an attacker outside on its parachute had set it in the
  air over MP_012GR's drop zone, and every attacker stood at its landing spot).
- **Combat log (BOT-38).** `[dev] bot_combat_log = N` writes each death with its cause (enemy, team kill, combat area,
  vehicle, fall, own explosive), a line per minute (deaths, kills, tickets or lives) and each bot's fight state
  every N seconds. Every era runs the same engine, so the same kill handler (0x0086DC90) logs BFBC1 and BF1943
  deaths too (BOT-39); `[dev] kill_probe` hooks the same function and must be off while the log runs.
  Each bot's line carries its slot in hand and every slot's magazine, reserve, capacity and magazine count
  (BOT-40); `bot_weapon` lines record sidearm switches; every 6 periods a `bot_aim` line gives shots and hits per
  range band (a shot is a magazine drop, a hit is the target's health dropping within 0.5 s).
- **Host contract (SIM-6; `host_contract.rs`).** Bot behaviour is proven offline; a live session only proves the
  host's reads and writes. `[dev] host_contract = N` writes a header line, then a `host_contract` line every N
  seconds: one row per player seen (team, life, seat, seat class read, position, stance, aim yaw, health,
  magazine, landed, distance to the foot mesh), the spawns, deaths and landings since the last line, the
  objectives as the host holds them, the Nemesis feed rate and its longest gap, and cumulative round-trip counters
  timed at frame resolution: a commanded stance read back within 1 s, the read aim yaw within 3 degrees of a
  command at most two frames old (and unasked turns over 45 degrees), an entry read in its seat within 2 s, a death
  with a health drop read in the 5 s before it, magazine reads in range and reloads. Off (0) by default; when off
  the only cost is two atomic loads per player update. A new level (or a new start of the bots) starts a fresh
  contract with its own header. Limits: health is read on foot only, so only on-foot deaths count for the damage
  check (deaths in a vehicle are logged with `veh` 1); a health read counts as bad only outside 0..1000 (a sanity
  bound; `hp_max` gives the largest read, BFBC2's soldiers have 100); a reload is the same slot's magazine rising at
  the same capacity, so a scavenged weapon of that slot and capacity also counts; seat round trips cover entries,
  switches within a vehicle and exits, not the ChangeVehicle button; a failed aim read shows as `yaw_missing`.
- **Kits by era (BOT-10, BC1-BOT-02).** A bot's role picks a kit from its side's list. BFBC2, Vietnam and BF1943
  keep BFBC2's map (Rifleman 0, Engineer and AntiArmor 1, Medic 2, Support 3; clamped to BF1943's three kits).
  BFBC1 has five kits and each role gets its own: Rifleman Assault (0), AntiArmor Demolition (1), Support Recon (2,
  the mortar strike), Engineer Specialist (3), Medic Support (4, the medkit). The roster's role cycle gives each
  side of 12 bots all five.

---

## 4. Tasks

The bot work is tracked by these task codes. Their status, scope and estimates are in the task registry
([TASKS.md](../../tasks/TASKS.md)); this page never states them.

| Task | Subject |
|---|---|
| `BOT-03` | targeting per vehicle seat and hand-held weapon |
| `BOT-07` | seat path, seat takeover, stationary guns, rides |
| `BOT-08` | Rush objectives found from the level |
| `BOT-09` | object part index against causeway's bake ordinal |
| `BOT-10` | bot kit choice clamped to the era's kit set |
| `BOT-11` | bots issue and follow orders and requests |
| `BOT-12` | every game mode's objective model |
| `BOT-13` | the v1 acceptance gate: a live matrix per era, mode and vehicle class |
| `BOT-14` | Faithful or BFBC2-style display |
| `BOT-15` | flying and sailing |
| `BOT-16` | vehicle follow-ups: turrets, passenger seats, vehicle choice |
| `BOT-17`, `BOT-18` | concealment: the detection meter, grass and foliage, live cues |
| `BOT-19` to `BOT-26` | believable play: personalities, aim, hearing, movement, destruction, callouts, learning, honest
difficulty |
| `BOT-27` to `BOT-30` | probability maps, team knowledge by voice, attack tokens, fire and manoeuvre |
| `BOT-31` to `BOT-33` | learning from the human's play, the commander as pacing director, camouflage and lighting |
| `BOT-34` | mode-aware behaviour |
| `BOT-35`, `BOT-36` | the commander: force-ratio allocation, reserve, match state |
| `BOT-37` | bots follow the commander's plan; live flag owners; M-COM state |
| `BOT-38` to `BOT-43` | fighting, sight, falls, the combat area, weapons and magazines, squad commitment, the variant
pass |
| `BOT-45` | seated sight and vehicle value |
| `BF43-BOT-03` | BF1943 bots spawn |
| `BC1-BOT-01`, `BC1-BOT-02` | BFBC1 bots; BFBC1 roles map to all five kits |
| `ONS-BOT-01` | friendly bots in Onslaught's co-op squad beside DICE's enemies |

---

## 5. Acceptance

- **Simulation:** Nemesis scenarios for each behaviour, with fixed seeds and identical replays.
- **Honesty audit:** every bot input must be observable to a human in that seat under the mode's rules (BOT-26).
- **Live (B4):** each mode in each era at DICE's full round lengths, plus one shortened smoke pass. Checks include:
  - bots do not see through grass;
  - a human's time-to-death stays within the range seen in human-versus-human play;
  - bots follow their leader's orders and hand the lead to a joining human.
