# Bots in OPFOR

**Status:** checked 2026-12-07. This page is OPFOR's bot specification: the project's rulings, how bots behave in
each era and game mode, how the host connects them to the game, and what is built or still planned.

How bots behave in general (perception, aim, squads, the commander, learning) is specified engine-neutrally in
Nemesis's `BEHAVIOUR_SPEC.md` (in the nemesis repository). This page adds
what is specific to OPFOR and its games. DICE's own AI (Kynapse, `.hpd` path data, area orders) is covered in
[ai-navkit.md](ai-navkit.md).

---

## 1. Rulings

These rulings hold until the project changes them.

### 1.1 Behaviour
- **Never perfect, never omniscient (2026-12-06).** Reaction time, aim and tactical skill vary per bot and per
  difficulty, but never reach aimbot accuracy. A bot never knows where an enemy or the player is unless a human in
  its seat could know it, and never sees through walls or opaque cover. Adaptive difficulty only moves skill within
  human-like limits.
- **No lasering through grass (2026-12-06).** Bots are hidden by grass and foliage the same way a human is
  (BOT-17, BOT-18).
- **Believable play (2026-12-06):** personalities, human-like aim, hearing and investigating, moving like a player,
  using destruction like a player, voice callouts in each era's own soldier voices, learning on every map, and honest
  difficulty (BOT-19 to BOT-26).
- **Advanced techniques (2026-12-06):**
  - for v1: probability maps for unseen enemies, team knowledge passed only by voice, attack tokens with first-shot
    fairness, and fire and manoeuvre with overwatch, timing and suppression (BOT-27 to BOT-30);
  - for the medium term: learning from the human's own play, the commander as pacing director, and camouflage and
    lighting in spotting (BOT-31 to BOT-33).
- **The commander is the pacing director (2026-12-06).** Each team's commander is simulated in Nemesis; it is not a
  bot or a player character. It paces only its own team and knows only what its team knows (BOT-32).
- **Behaviour depends on the game mode (2026-12-06),** not only the objective plan (BOT-34).

### 1.2 Squads, orders and display (2026-12-05)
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
| Conquest | BFBC2, BFBC1, BF1943 | Spread over the flags, take undefended flags behind the lines, react to the ticket bleed. |
| Rush | BFBC2 | Attackers value their limited tickets and push in coordinated waves. Defenders fortify, mine the approaches, defuse armed M-COMs and fall back to the next base. |
| Squad Rush, Squad Deathmatch | BFBC2 | Small-team survival: careful play, tight squads. In SDM the vehicle is a prize. |
| Gold Rush | BFBC1 | Rush-style waves, with heavy use of destruction to reach and expose the crates. |
| Air Superiority | BF1943 | Dogfighting; spare bots man the anti-aircraft guns (B5). |
| Onslaught | BFBC2 | Friendly bots stay with the human, revive them and protect the shared lives. Enemies are DICE's AI (§1.3). |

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
  The reader now walks the level's entity ring (the game context +0x04, ring at +0xB4, entity at node +0x08) and
  keeps the interactions it finds (`mcom_watch::ring_interactions`; a `bot_mode` `interactions` log line).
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

The bot code (`crates/opfor-bots`, built as `opfor_bots.dll` beside `OPFOREngine.exe`, round HOST-11) links Nemesis
and runs it in the host's process once per game tick. The host loads the DLL above the game's image and talks to it
through one table each way (`crates/opfor-bots-abi`); a missing DLL or one from another build is an `ERROR: bots off`
line in the host log, and the game runs without bots.

### 3.1 Commanders and squads
- The bot code runs in `opfor_bots.dll` (crates/opfor-bots, HOST-11), loaded above the game's image in the same process and on the same tick, behind a small version-checked C table (crates/opfor-bots-abi). Without the DLL the game runs without bots.
- `opfor_nemesis.rs` creates one Nemesis commander per team. It mirrors the game's own squads under them (B2 and B3),
  so the human's squad and the bots' squads share one plan. The host supports teams 1 to 4 (Squad Deathmatch).
- **Teams by mode (BOT-MODES).** With `bot_teams = auto` (the default) the host waits for the mode, then deals the
  bots by the mode's roster: Squad Deathmatch four teams of four (as many teams as the level has kill counters),
  Squad Rush 4 v 4, everything else 16 a side in BFBC2 and Vietnam and 12 a side in BFBC1 and BF1943. The human's
  team counts its human, and bots that fit nowhere are not created (a `bot_mode` `deal` log line). A human not yet
  on a team (the deal comes before the human picks one) takes a place on the team with the most room
  (`human_unplaced`; round BOT-MODES-2: Squad Rush dealt 8 bots for 4 v 4). A number 1-4
  forces that many teams, dealt round-robin.
- **M-COMs are armed and defused by bots (BOT-08).** The M-COMs in play (read live, below) are use points: the
  attackers' to arm (2 s hold), the defenders' to defuse an armed one (5 s). One bot per M-COM claims it, walks to it,
  faces it and holds interact (`EIA_INTERACT`), the game's own use test (2 m, facing). The host logs the use board's
  counts as `bot_mode` `use` lines.
- Bot leaders receive the commander's ranked objectives; human leaders' orders override them. Objectives that score
  the same (every neutral flag at a Conquest round's start) rank nearest-first from the team's squads, so each side
  takes the flags on its own half first (BOT-39; before, both sides ran for the lowest-numbered flags, and on Wake
  one side never captured).
- **Each bot's objective is its squad's (BOT-37).** The host gives a bot the objective the team's commander gave its
  squad: the squad's current order (the commander's planned mission, or its human leader's order), else its planned
  mission, else the plan's task for it; a bot outside the game squads takes its squad node's order. The host checks
  every 10 steps and moves a bot when its squad's objective moves. Only a bot with no plan yet (just spawned, no
  squad, no objectives) gets the fallback: the nearest flag its team does not hold, or the nearest M-COM in play,
  spread over the three nearest. Before BOT-37 every bot took that fallback, whatever the commander planned.
- **Live match state (BOT-37).** On each commander replan the host reads every flag's owner (capture point owner
  +0x94 while its captured flag +0xAC is set; type object 0x01BF3478), so captures and losses reach the plan; before,
  each flag kept the owner it started with. Rush's M-COMs are read from their arm and defuse interactions
  (`ServerInteractionEntity`, type object 0x01BF2668; `InteractionEntityType` data +0xAC, `TeamId` data +0xA0;
  enabled bit +0x26 bit 3). The level's event graph switches the pair: arming enables the defuse and disables the
  arm, defusing the reverse, the M-COM's destruction disables both, and its stage's start enables the arm. So an
  M-COM is in play while either is enabled, armed while only the defuse is, and destroyed once both are off after it
  was in play. The commander gets the charges (`ChargeState::Armed` / `Destroyed`) in its mode state; only M-COMs in
  play are objectives, and Rush's two capture points (the bases) never are. All of it is on every player's HUD:
  the markers of the M-COMs in play, a planted charge's blinking marker and voice-over to both teams, the minimap's
  flag colours. The commander still knows of enemies only what its own team reported.
- **Owner changes only (BOT-41).** The host tells Nemesis a flag's owner only when it changes. Before, it re-sent
  every flag's owner each step; Nemesis took each report as a change and cleared every squad's order on every plan,
  so the 20 s order hysteresis never held and a squad's order could swap between two flags about once a second.
- **Commitment (BOT-42).** On MP_005 squads still swapped between two flags at the 20 s hysteresis: the
  commander's nearest-unit allocation moved a squad whenever two objectives' scores crossed. Nemesis now keeps a
  squad on its way to its objective (not yet within 30 m, for up to 120 s) unless the new one scores at least 25%
  higher or the current one is gone; captures, losses and urgent orders still move it at once (nemesis
  BEHAVIOUR_SPEC §8.1, scenario test `phase13_game_squads`).
- **Urgent-defence hold (BOT-16).** One MP_005 squad still flipped between defending flag 1 and attacking flag 5
  every 21-38 s: the commander's reserve commit to a threatened own flag is urgent and skips the hysteresis, and as
  the threat flickered the ordinary re-plan took the squad away again. Nemesis now holds an urgent defend order for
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
  `blind_fire` must stay 0), and each new sighting writes a `bot_aware` line (`dist_m`, `conc`, `stance`,
  `human`, `fill_s`; at most 6,000 a session).
- **Sight (BOT-38).** A bot sees up to 120 m, in the direction it last aimed or moved; the line to the target's head
  must be clear of the level's terrain and buildings (causeway's TACT layer through `NavWorld::visible`). The meter
  still fills more slowly with distance and off the view centre. Before BOT-38 every bot looked along +X and saw
  through hills, out to 60 m only. On a level without a causeway bake (BFBC1, BF1943 and the other console levels;
  §3.4) the line is checked against the ground of the level's HPD route graph instead, sampled every 4 m: hills and
  ridges block it, walls and buildings do not yet (BOT-39).
- **Hands (BOT-38).** A gadget a bot asks for (ammo box, medkit, repair tool) is taken out, used once and put away
  (`EiaSwitchPrimaryWeapon`), then not again for 20 s; a bot with an enemy to shoot keeps its gun out.
- **Bot updates and the bot lock (BOT-40).** Every bot gets its input in the server's player update, which takes
  the bot state only if it is free (it never waits). The client's input hook also observed the local human, on the
  client's thread at the client's rate, and stepped Nemesis there. In a fight it held the bot state while the server
  updated the bots: a third to half of all bot updates found it taken and the bot got no input for that frame (it
  stood still, and its last trigger state kept firing at a stale aim). It also stepped Nemesis in the middle of a
  server frame. The server's update already observes the human, so the client hook now stands in only when no
  server player update has run for a second. The combat log writes a `bot_lock` line (updates that found the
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
- **Primary weapon (BOT-42).** BOT-40's log read every BFBC2 and BFBC1 bot's primary as 6 rounds x 6 magazines.
  The read is right (it gives DICE's own values for the M9, M1911, Garand and Springfield); 6 x 6 is DICE's
  ammunition data of the Saiga-12 and USAS-12, shotguns in every BFBC2 kit's unlocks, not any kit's default
  primary. A human's deploy screen sends the chosen weapons' asset ids into the player's selection
  (`ServerPlayer` +0xD88, through 0x6590F0); the game applies it at spawn (0x706AF0). Nothing sent a bot's
  choice. The host now sets each bot's selection to its kit's default primary (`Weapons[0]`, kit data: count +0x1B8, elements at *(+0x1C0))
  before it spawns; `SPAWNED` lines name it (`primary=... set=true`) and the combat log writes one `bot_primary`
  line per life (the weapon's id and name, and whether it is the kit default). Not yet live-proven.
- **The variant pass (BOT-43).** BOT-42's selection was not enough: bots still spawned with the USAS-12 Slug. After
  the selection is applied (0x706AF0) the soldier's set-player (0x6C0FD0; it writes the player to soldier+0x220
  first, so the soldier always has an unlock owner) calls 0x6BD480, its only caller. That pass places every
  `WeaponUnlock` that is neither selectable nor bundled with a selectable (+9 / +8 both 0) when 0x6C97D0 says
  the player owns it: a null `Persistence` or `WeaponType` 0 always counts as owned, otherwise bit `BitIndex`
  (+0x4C) of the player's unlock bits (word pointer +0x16C, count +0x174). The host grants every player all
  progression by default, bots included, so the pass placed variant unlocks such as the Slug over the kit's
  default. The host now hooks 0x6BD480 and skips it for bot players only (`loadout::BotPlayers`, a lock-free set);
  humans keep it. `bot_variant` lines log the first runs and skips with the player's unlock-bit count. No weapon
  is swapped after spawn: a post-spawn swap crashed at eip 0x7EF0F0 (from 0x785DAD) after a vehicle entry.
- **Ammunition from the fallen (BOT-42, BF1943).** BF1943's own data gives primaries and pistols endless reserves
  (`NumberOfMagazines` -1) and refills its gadgets by itself; on that data no bot runs dry. The installed BF1943
  carries BFBC2-convention magazines (Garand 8 x 6, Thompson 30 x 4, pistols 7 x 4) and its kits drop a bag at
  death that refills a soldier who walks over it (`HasAutomaticAmmoPickup`, 2.5 m, 45 s). Riflemen and the
  Japanese kits have no sidearm, so their bots stayed dry until they died. A BF1943 bot with every firearm dry now
  walks to the nearest fresh bag (under 45 s old, within 60 m) of a death it was within 40 m of, stands on it for
  1.5 s, and gives a bag up after 20 s; it never knows of bags it could not have seen or heard (`scavenge.rs`,
  `bot_scavenge` lines). Other eras' bags refill nothing by walking (spec ANIM-KIT-3), so this runs on BF1943 only.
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
- **Turret aim (BOT-16).** Turrets never turned: the host drove `EiaYaw` on gun seats and measured the gun's yaw
  from the vehicle's own matrix. DICE's turret control (0xE78A50) reads AI action 5 (`EiaRoll`) for traverse and
  action 4 (`EiaPitch`) for elevation. The host now finds the seat's rotors (`ChildRotationBodyData`:
  `RotationInput` +0x38, `RotationAxis` +0x1C) among the seat component's ancestors in the vehicle's component
  block (count byte +0xE; record i at block+(i+1)*0x10, parent byte +0xD; transforms after the records), reads
  the rotor's world transform, and closes the loop on the gun's real yaw and pitch (`turret.rs`). A seat aims the
  shallowest traverse rotor in its own subtree: the first ancestor below the vehicle's root holding one (MP_005's
  tank: the gunner's seat 26 sits under plain child 25 of the main turret 23, beside its own ring 27 with elevation
  28). The driver's seat without one lays the shallowest traverse rotor no other seat owns (the tank's main gun);
  other seats without one aim nothing. Each axis learns its input's sign from the gun's own motion against the
  direction it asked for (two contrary 10-tick windows flip it): learning from the error alone flipped up to 139
  times in a round, because a moving aim grows the error whatever the gun does. A rotor driven hard that stands still for six
  windows tries the other sign (an elevation that had learnt the wrong sign on a moving hull sat at its stop,
  where no motion could teach it back; unit-tested, not yet live-proven). A gunner fires only within
  0.08 rad of its aim. Aim error stays BOT-20's: no aim help. A seated bot with nothing to fight sweeps its view
  (nemesis `Aimer::sweep`, 0.5 rad/s): on MP_005 seated bots stared where they last looked and saw a target in 2%
  of their samples against 15% on foot.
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
- **Seated sight (BOT-45).** BOT-16's runs had 0 kills from vehicle seats: seated bots saw a target in 0-2% of
  samples (on foot 13-15%). Replaying BOT-16's logged pairs against MP_005's causeway sight field showed why:
  most seated samples came from a tank parked at (4, 61, 329) whose every sight line was blocked at 0 m, at any eye
  height up to 3.5 m: the field holds the solid the vehicle sits in (its own hull, a gun nest, crushed cover). The
  host now hands each seated bot's eye to nemesis (`SeatEye`): the seat's gun (the rig's elevation rotor origin,
  0.4 m up, facing the gun's yaw, so the view cone turns with the turret), else 1.8 m over the vehicle's origin, or
  1.2 m over a passenger who keeps his own weapon (`bot_veh` `eye` lines). Nemesis starts a seated ray where it
  leaves that solid (within 4 m) and ends a ray to a seated target where it enters its hull; solid after open air
  still blocks. Offline on the same pairs: 0 of 82 blocked seated pairs opened before, 16 after.
- **Vehicle value (BOT-45).** The planner chose by time alone, so bots walked whenever walking was a few seconds
  faster (2-9 boardings in 10-30 min on MP_005). causeway's `MmOptions::class_time_permille` now counts time
  aboard at a share of walking time: heavy vehicles (tanks, APCs) 600, light vehicles and boats 800, helicopters
  900 (`causeway_nav::vehicle_values`); the saving grows with the distance driven, so far objectives favour
  vehicles. Plans still report true times.
- **BOT-45 live (MP_005).** 10 min before the aim fix: seated bots saw a target in 9.3% of samples (BOT-16:
  0-1.9%), 12 of 37 in-view chances (on foot 96 of 238); 5 boardings, 20 seatings (BOT-16: 2, 12). A seated gun
  aimed from the hull's feet (aim pitch +0.09 rad on infantry 15 m away where the gun 3 m up needed about -0.09), so
  nemesis now aims a seated agent from its seat eye, and a crew that stops to fight is no longer put out by the
  15 s stall rule. 30 min after: 8 boardings, 18 seatings, but most seated time was one tank parked on the flag at
  (4, 62, 326) among buildings (seated sight 1.0%, 3 of 33). Still 0 kills from vehicle seats and no seat 2 / 3 in
  either run; Harbour has no causeway bake, so its bots never plan a vehicle (open).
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

### 3.4 Navigation
- Paths come from causeway's navmesh through Nemesis's `NavWorld`. Grass (BOT-18) and destruction state feed it.
  DICE's NavKit / k-navbuild output is being retired in causeway's favour.
- **Levels without a causeway bake (BOT-39).** Only a few BFBC2 levels have a `.cwnav` yet; every console-era level
  (BFBC1, BF1943) falls back to the level's DICE HPD route graph. Before BOT-39 that graph reached Nemesis only as a
  navmesh of 2 m node squares, whose path search failed whenever a bot or its goal stood off those squares, so no bot
  ever planned or moved (any era with `nav_backend = legacy` had the same fault). The host now hands Nemesis a
  `NavWorld` over the infantry graph (`hpd_world.rs`): it snaps the bot (40 m) and the goal (60 m) to graph nodes near
  their height, runs A* priced by the cost overlay, and, where the graph is split by water (Wake's two carrier decks
  are 170–180 m from the island), plans walk–swim–walk legs through the closest node pair of the two parts (at most
  300 m of water, only from a smaller part towards a larger one, never back onto a deck). A soldier whose nearest node
  is more than 6 m above it (in the sea at a deck's side) is planned as a swimmer, to a node it can climb onto. Bots
  off a deck fall into the sea; the fall watch (BOT-38) opens chutes on the higher drops. Boats and other vehicles
  there wait for causeway bakes of those levels.
- A capture point no foot path joins to any other point is nobody's objective (BOT-38: MP_005's two base flags; the
  commanders sent squads there and every plan failed). The central fallback objective is seeded only after three
  discoveries found no capture point.
- **Falls (BOT-38).** A bot falling faster than 9 m/s for 0.3 s holds its parachute key (`EiaToggleParachute`):
  MP_012GR's attacker spawn is about 105 m up, and before BOT-38 every attacker fell to its death there.
- **Combat area (BOT-38).** Rush moves each side's combat area as bases fall; the game kills a player who stays
  outside it past its countdown, scored as a suicide. The host reads each combat area's list of players outside it
  and walks a bot on it back towards its own base (else to where it last stood inside); its team's objective there
  is held back to that point until the area moves (`[dev] bot_area_guard`, on by default).
- **Combat log (BOT-38).** `[dev] bot_combat_log = N` writes each death with its cause (enemy, team kill, combat area,
  vehicle, fall, own explosive), a line per minute (deaths, kills, tickets or lives) and each bot's fight state
  every N seconds. Every era runs the same engine, so the same kill handler (0x0086DC90) logs BFBC1 and BF1943
  deaths too (BOT-39); `[dev] kill_probe` hooks the same function and must be off while the log runs.
  Each bot's line carries its slot in hand and every slot's magazine, reserve, capacity and magazine count
  (BOT-40); `bot_weapon` lines record sidearm switches; every 6 periods a `bot_aim` line gives shots and hits per
  range band (a shot is a magazine drop, a hit is the target's health dropping within 0.5 s).
- **Kits by era (BOT-10, BC1-BOT-02).** A bot's role picks a kit from its side's list. BFBC2, Vietnam and BF1943
  keep BFBC2's map (Rifleman 0, Engineer and AntiArmor 1, Medic 2, Support 3; clamped to BF1943's three kits).
  BFBC1 has five kits and each role gets its own: Rifleman Assault (0), AntiArmor Demolition (1), Support Recon (2,
  the mortar strike), Engineer Specialist (3), Medic Support (4, the medkit). The roster's role cycle gives each
  side of 12 bots all five.

---

## 4. Status

**Built** means merged and tested; **partly** means some parts are merged.

| Task | What | Status | Est. |
|---|---|---|---|
| BOT-07 | Seat path, seat takeover, stationary guns, rides | built | |
| BOT-10 | Bot kit choice clamped to the era's kit set | built | |
| BOT-17 | Concealment: detection meter, grass and foliage, cues; continuous awareness, hearing / callout caps, fire only at live full-awareness sight | built; live check pending | |
| BOT-18 | Grass from each level's data; live stance, firing and spotted cues | partly (parts 1–2; the live check is queued with the `bot_aware` / `blind_fire` audit) | 10 h |
| BOT-03 | Targeting per vehicle seat and hand-held weapon | planned (later) | 32 h |
| BOT-08 | Rush objectives found from the level | planned | 12 h |
| BOT-09 | Object part index vs causeway's bake ordinal | planned | 6.5 h |
| BOT-11 | Bots issue and follow orders and requests | built: game squads, bot leaders' orders through 0x659400, spots both ways, request board; requests not voiced; live check pending (§3.1) | 24 h |
| BOT-12 | Every game mode's objective model | planned (v1) | 22 h |
| BOT-13 | v1 acceptance gate: live matrix per era, mode and vehicle class | planned (v1) | 8 h |
| BOT-14 | Faithful vs BFBC2-style display | built: `user/commands.ini` from Setup and the Hub, per-era profile in the host (§3.1); live screenshots pending | 6 h |
| BOT-15 | Flying and sailing | built: helicopters, BF1943 planes and boats through the seat input path, LCVP release for bots (§3.3); live check pending; plane landing left over | |
| BOT-16 | Vehicle follow-ups: turrets, passenger seats, vehicle choice | built: turret aim on the game's rotor actions, named seat refusals and the vehicle cap, humans first (§3.3); human seat takeover needs the user | |
| BOT-19 | Personalities | planned (v1) | 10 h |
| BOT-20 | Human-like aim | built: per-bot reaction, flick and settle, tracking lag, lead error, sway, recoil, flinch, opening shots, bursts by range, caps; `bot_aimstat` audit (§3.2); live check pending | 14 h |
| BOT-21 | Hearing and investigating | planned (v1) | 10 h |
| BOT-22 | Moving like a player | built: strafes and stops, back-off, stance with hold, sprint, heading limit (§3.2); live check pending; route variety left over | 14 h |
| BOT-23 | Using destruction | planned (v1) | 14 h |
| BOT-24 | Voice callouts in each era's VO | planned (v1) | 8 h |
| BOT-25 | Learning on every map | planned (v1) | 12 h |
| BOT-26 | Honest difficulty and the honesty audit | planned (v1) | 10 h |
| BOT-27 | Probability maps | planned (v1) | 8 h |
| BOT-28 | Team knowledge by voice | planned (v1) | 6 h |
| BOT-29 | Attack tokens, first-shot fairness | planned (v1) | 6 h |
| BOT-30 | Fire and manoeuvre with overwatch | planned (v1) | 8 h |
| BOT-31 | Learning from the human's play | medium term | 12 h |
| BOT-32 | Commander as pacing director | medium term | 8 h |
| BOT-33 | Camouflage and lighting in spotting | medium term | 8 h |
| BOT-34 | Mode-aware behaviour | planned (v1) | 8 h |
| BOT-35 | Commander upgrade: force-ratio allocation, reserve, ticket / time / mode awareness, situational priority and risk | built | |
| BOT-36 | Host feeds the commander the match state (tickets, flags, charges; the game has no round clock) | built | |
| BOT-37 | Bots follow the commander's plan; live flag owners; M-COM armed state | planned (v1) | 6 h |
| BOT-38 | BFBC2 bots barely fight; Rush attackers kill themselves | built | |
| BOT-40 | Bots fire without killing | built: no lost bot updates (§3.2), game magazine and reload, sidearm switch, sights, body aim, lead speed, range gate for limited ammunition | |
| BOT-41 | A squad's order swaps between two flags | built: owner changes only (§3.1) | |
| BOT-42 | BFBC2 / BFBC1 primaries read 6 x 6; BF1943 bots stay dry; MP_005 squads swap flags | built: kit default primary (§3.2), BF1943 kit-bag resupply (§3.2), squad commitment (§3.1); live check pending | |
| BOT-43 | Bots spawn with the USAS-12 Slug | built: the variant pass skipped for bots (§3.2), urgent-defence hold (§3.1) | |
| BOT-45 | No kills from vehicle seats, no seat 2 / 3, crews parked | built: seated sight and vehicle value (pass 1); seated fire, seat guns and shot counter, gunner's seats, riders wait for a coming driver, overwatch for parked crews, team need (pass 2, §3.3); live check pending; coaxial MG switch left over | |
| BOT-39 | Console-era bots never move or fight (BF1943, BFBC1) | built: the HPD graph as Nemesis's `NavWorld` (§3.4), graph-ground sight, nearest-first neutral flags (§3.1), combat log proven on BFBC1 kills | |
| BF43-BOT-03 | BF1943 bots never spawn | built (BOTSPAWN-ERAS fix, live-proven by BOTSPAWN-LIVE and BOT-39 on Wake) | |
| BC1-BOT-01 | BFBC1 bots (first step: they spawn) | spawn fix live-proven (BOTSPAWN-LIVE, BOT-39 on Harbour); the rest planned | 18 h |
| BC1-BOT-02 | BFBC1 roles map to all five kits | built (§3.4 Kits by era) | |
| ONS-BOT-01 | Friendly bots fill Onslaught's co-op squad beside DICE's enemies | planned (later) | 17 h |

The task registry ([../tasks/TASKS.md](../tasks/TASKS.md)) is the source of truth for scope and estimates; this
table summarises it.

---

## 5. Acceptance

- **Simulation:** Nemesis scenarios for each behaviour, with fixed seeds and identical replays.
- **Honesty audit:** every bot input must be observable to a human in that seat under the mode's rules (BOT-26).
- **Live (B4):** each mode in each era at DICE's full round lengths, plus one shortened smoke pass. Checks include:
  - bots do not see through grass;
  - a human's time-to-death stays within the range seen in human-versus-human play;
  - bots follow their leader's orders and hand the lead to a joining human.
