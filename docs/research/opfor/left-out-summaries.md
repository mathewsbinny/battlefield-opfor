# project-opfor-bfbc2 documents left out, summarised

> Origin: eight documents of project-opfor-bfbc2 (main f3a70ec) that were **not** copied into this knowledge base,
> because they contain Ghidra auto-names, pseudo-C or reconstructed script, which this repository never carries.
> These summaries were written fresh for KB0 (2026-11-27) in plain language. See [MIGRATION.md](MIGRATION.md).
>
> **KB1 (2026-11-28):** the originals' home is decided: round DOC1 (2026-11-27) moved the seven research files to the
> private decompilation repository (`<private>/opfor-research/research/`); `DEVELOPMENT_NOTES.md` has a copy there
> (`<private>/opfor-research/DEVELOPMENT_NOTES.md`) and also stays in project-opfor-bfbc2 until OR13 merges. The
> summaries' facts are carried by the topic articles ([ai-navkit.md](../../engine/ai-navkit.md),
> [persistence.md](../../engine/persistence.md), [input.md](../../engine/input.md),
> [host-patching/](../../engine/host-patching/README.md)) and the suite's spec, which cites the private originals.
>
> **KB4 (2026-11-28):** each document now has a cleaned public version in [clean/](clean/README.md), written from its
> private original: every fact, finding, decision, date and address kept, no decompiled code, auto-names or
> reconstructed script. `BFBC2_DECOMP_RESEARCH` became a structured index and `DEVELOPMENT_NOTES` a chronological
> digest. The summaries below stay as KB0 wrote them; the table's last column and each section's first line point to
> the cleaned version.

| Origin | Last changed | Why left out | Cleaned version (KB4) |
|---|---|---|---|
| `DEVELOPMENT_NOTES.md` | b2fa763, 2026-11-27 | 56 Ghidra auto-names and pointer expressions | [clean/DEVELOPMENT_NOTES.md](clean/DEVELOPMENT_NOTES.md) (chronological digest) |
| `research/AUDIT.md` | 08cb281, 2026-10-29 | Ghidra auto-names, a pointer expression | [clean/AUDIT.md](clean/AUDIT.md) |
| `research/BFBC2_DECOMP_RESEARCH.md` | 8a66088, 2026-10-31 | 167 Ghidra auto-names, pseudo-C: belongs with the private decompiled database | [clean/BFBC2_DECOMP_RESEARCH.md](clean/BFBC2_DECOMP_RESEARCH.md) (structured index) |
| `research/BFBC2_NAPISAL_RESEARCH.md` | b107002, 2026-10-21 | Ghidra auto-names | [clean/BFBC2_NAPISAL_RESEARCH.md](clean/BFBC2_NAPISAL_RESEARCH.md) |
| `research/WW2_VO_EVENTS_RE_2026-11-14.md` | d90d39e, 2026-11-14 | C / C++ function signatures | [clean/WW2_VO_EVENTS_RE_2026-11-14.md](clean/WW2_VO_EVENTS_RE_2026-11-14.md) |
| `research/WW2_LANDING_GEAR_RE2_2026-11-14.md` | d90d39e, 2026-11-14 | reconstructed pseudo-code | [clean/WW2_LANDING_GEAR_RE2_2026-11-14.md](clean/WW2_LANDING_GEAR_RE2_2026-11-14.md) |
| `research/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md` | d90d39e, 2026-11-14 | a reconstructed line of a menu movie's script | [clean/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md](clean/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md) |
| `research/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md` | d90d39e, 2026-11-14 | pointer and cast expressions | [clean/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md](clean/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md) |

The facts in these documents are also summarised in the topic articles: [../../engine/README.md](../../engine/README.md)
and [../../eras/README.md](../../eras/README.md).

## DEVELOPMENT_NOTES.md (2026-10-14 to 2026-11-21)
Cleaned version (KB4, 2026-11-28): [clean/DEVELOPMENT_NOTES.md](clean/DEVELOPMENT_NOTES.md).

The technical notes for building and working on Project OPFOR BFBC2. All addresses are for PC build 795745, and the
core refuses to patch bytes that do not match.

### 1. Layout and build
- A launcher starts a standalone game copy (the base game without the online-emulator files). OPFOR's core loads as
  the game's `dinput8.dll`. Settings, the map catalogue, the local profile, stats and logs sit beside it.
- Pristine copies of every modified game file are kept; the base install is never touched, so the base game still
  runs its online emulator side by side.
- The modding tools live in the separate tool suite next to OPFOR, found through an environment variable or as the
  sibling folder.
- Git holds source, scripts, docs and research notes; game files, original copies, work output and the Ghidra
  database are ignored.

### 2. The core (the game's dinput8.dll)
- **Start-up:** the core fixes the working directory and installs the network guard and user-data separation before
  the game's entry point. All hooks and patches are then prepared and committed in one atomic batch while the other
  threads are suspended briefly (an earlier design froze start-up by suspending them too long). UTF-8 byte-order
  marks are stripped from the ini files.
- **Network guard:** connects, sends and lookups go to loopback only; web requests always fail; the executable's own
  run-time function lookups are routed too; every blocked call is logged.
- **User-data separation:** its own Documents folder, registry key and mutex names.
- **Offline multiplayer:** the "host local" menu command builds a start request; a patch makes the session use the
  in-memory transport instead of sockets, which never listened. Offline matches then run with full MP rules. Never
  change the menus' "is live" flag: it means "running in the engine"; online gates are removed per call site instead.
- **Offline server browser:** a hook on the main-menu dispatcher fills the browser with one row per level and mode
  from the engine's own level catalogue, with friendly names from `maps.ini`; joining a row starts a local host on
  that level. Onslaught rows and an Onslaught entry in Offline Matches were added.
- Diagnostic probes (51, off by default since 2026-11-09) and navigation research tools (collision sampler,
  generator driver, force-AI, sector offsets, unit counters) are research-only options.

### 3. Game files and tools
- Bundle tools and binary DBX editing run in the suite's Rust core; the old executables are retired.
- Menus are EA APT movies; patches are byte-offset recipes applied to pristine bundles by the menu build.
- HUD events, and button prompts that follow the input device (built, play test pending).
- **Install model (2026-11-21):** every whole-file write into the game copy goes through one install ledger, so it can
  be planned, applied and reverted. Tests use fake game copies.

### 4. Player Profile, unlocks and Redeem Code, and the content projects
- The Player Profile (name and clan tag, the game's own validation) replaces the online login screen and feeds the
  join message and the scoreboard name.
- Progression unlocks and the offline Redeem Code are tested in game. Local stats are written at round end in place
  of the EA upload; the full-round test is pending. Offline Weapons & Gadgets and My Stats screens are built, play test
  pending.
- Planned and on hold: a server settings file and an installer.
- **Onslaught:** the community mod's three maps imported from the user's own install; all four console Onslaught maps
  ported through a staged builder from the user's console files onto the Linux server levels; load-tested, not played.
- **WW2:** BF1943's Pacific maps (Wake Island first) playable offline in the Pacific War mode, with weapons, bayonets,
  vehicles, repair stations, loading pictures, VO events, a landing-gear latch (not yet seen working) and Coral Sea in
  Air Superiority. Map-editor exports are built but not tested in game.

### 5. Phase 0 audit
The client has the full campaign AI and treats AI soldiers as a player type. AI starts when the level's `HasAI` is set
and the server's AI setting is on (the default), verified live. The path-data gap on stock MP maps and the
generator's licence gate led to NavKit.

### 6. NavKit
- A replacement for Kynapse's generator (then clean-room; the user removed the clean-room rule on 2026-11-27).
- The format is fully decoded and written byte-exactly; path data generated for all 13 campaign levels; an offline
  sampler measures stock MP maps.
- The goal is DICE's content, not its bytes. The last measure in these notes: 98.2 % of DICE's ground and 98.8
  connectivity over 15 levels.
- Squad movement on sp_004_b reached 100 % after writer fixes (one node per surface, nodes sorted by id, order
  nodes), which also cured an unload crash. Vehicle path data, boat meshes and a cross-domain planner exist as offline
  prototypes.

### 7. Known issues and to do
- **ONS_MP_002:** units walk toward the map edge on DICE's data (unexplained); attackers shuffle after the first
  M-COM; route failures at one spot (a run-time query issue); M-COM targets moved onto walkable area (play test
  pending). Fixed: AI not firing (template), missing sector offsets, the scoreboard name.
- **Stock MP maps have no AI layer;** the suite's stock-MP tool authored Atacama Conquest and Valparaiso Rush, waiting
  for a play test.
- **Nelson Bay:** objective A could not be captured (later explained: console Onslaught uses capture points), one
  building indestructible, AI stalls; see-through objects likely on the community mod's maps.
- **Open user goals:** bots named and on the scoreboard; randomised kits across all classes; full console Onslaught
  parity; ladder links; routes across foot, vehicle, boat and air; breach links through destroyed walls.
- **Smaller items:** NavKit's slope and step rule choice; unseen generator seeds; the installer; the Wireshark
  no-traffic check; removing the kill and capture probes once answered.
- **Where to resume (2026-10-31):** play tests pending for Weapons & Gadgets / My Stats, button prompts, the stock-MP
  builds, NavKit on ONS_MP_002, a NavKit vehicle file, the full-round stats test; Isla Inocentes' road-sign renderer
  crash and the disabled explosive objects; overall progress estimated at about 67 %; aim assist still needs the
  aimer instances located in memory.

## research/AUDIT.md (2026-10-14, updates to 2026-10-26)
Cleaned version (KB4, 2026-11-28): [clean/AUDIT.md](clean/AUDIT.md).

The Phase 0 audit: what the stock game and its data provide for offline bots, controllers and aim assist, path data
and vehicle AI, what existing mods offer, and what is unknown.
- The PC client contains the complete campaign soldier AI: goals, behaviours, squads, orders, cover search and
  difficulty profiles. Bots can be built on the engine's own AI.
- AI soldiers are a player type; spawners carry an AI-player or human-player type.
- AI starts during the server level load when the level's `HasAI` flag is set (byte +0x3AE of the level data) and
  the server's AI setting is on (the default). A campaign level (SP_005) ran this way through the offline MP path.
- A campaign level loaded alone as MP stalls in session state 14; it needs the MP game-mode entities (game mode,
  auto-team, teams, human player, life counter, objectives, human spawns).
- Every stock MP map has team-owned spawns at its bases and flags; many are typed as AI-player spawns but are the
  human spawn points the capture points list.
- Stock Kynapse path data exists only for the 13 campaign levels (the community mod adds Valparaiso, Isla Inocentes
  and Atacama Onslaught data); console path data is byte-identical to PC; about 13 stock MP maps have none.
- The generator is compiled into the client but its map-builder stage needs a FLEXnet developer licence, which OPFOR
  does not bypass; hence NavKit.
- Native vehicle-AI building blocks exist (vehicle behaviour data, pilot and air-attack goals, AI vehicle spawners, a
  flying-AI flag).
- Controllers (corrected 2026-10-23): the PC reads pads through DirectInput only; aim assist is gated per soldier and
  the PC data zeroes the console aimer values.
- Existing mods: reference only, reuse with credit (the community mod pack), or a navigation option
  (recastnavigation). Cracks and emulator binaries are not used.
- **Open then:** do bots count on the scoreboard and for tickets; does aim assist work with console values; the
  stock-MP experiment's play test; reuse of campaign path data; one level-load gate of unknown meaning.

## research/BFBC2_NAPISAL_RESEARCH.md (2026-10-14 to 2026-10-21)
Cleaned version (KB4, 2026-11-28): [clean/BFBC2_NAPISAL_RESEARCH.md](clean/BFBC2_NAPISAL_RESEARCH.md).

A read-only analysis of the community BBC2 ModPack v5 (AI on multiplayer-style levels), what it proves, and how
OPFOR imports and fixes its Onslaught levels.
- The mod pack was released for open community use; OPFOR reuses it with credit ([../../../CREDITS.md](../../../CREDITS.md)).
  EA content inside it is taken from the user's own install by an import step, never bundled.
- It is a full game install with a retail executable, so the mod is data only; its proxy DLLs are older
  online-emulator hooks OPFOR does not need.
- About 22 playable level variants (three Onslaught co-op Rush maps, campaign maps as MP, Air Superiority, Tank Battle
  and others), no new mode types: all use Conquest or Rush rules.
- The Onslaught path data is stock Kynapse format, byte-identical to the console DLC's files.
- Atacama Onslaught shows that Rush, AI soldiers, AI vehicles and path data run together in this executable, and that
  humans and AI share the spawn entity. Onslaught is scripted co-op against stage-bound defenders.
- AI settings retuned for MP-sized maps; four console Onslaught difficulty profiles.
- An imported level needs its registration (package manifest, bundle manifest), its description in the startup
  bundle, and for Isla Inocentes ten campaign assets from the user's own sp_005.
- Missing sector offsets made route requests from some sectors fail; the import now writes them from the path data's
  own sector ids.
- "Aim but never fire": the spawners use a placeholder soldier template with no combat field of view; the fix packs
  DICE's campaign grunt template chain and points the spawners at it (pack-and-swap, swap only or skip per level).
- Nelson Bay: built by OPFOR by merging console Onslaught gameplay onto the PC Linux server level (the client level
  lacks the AI physics parts); its cull-tree slots were remapped object by object to fix see-through houses.
- **Open:** a re-test of the cull-slot fix; whether Atacama's cull tree is affected; a second Onslaught stage; parity
  with the console templates.

## research/WW2_VO_EVENTS_RE_2026-11-14.md (2026-11-14)
Cleaned version (KB4, 2026-11-28): [clean/WW2_VO_EVENTS_RE_2026-11-14.md](clean/WW2_VO_EVENTS_RE_2026-11-14.md).

A static study of where the executable raises voice-over events, for the ported BF1943 VO data.
- The VO event-type enumeration has 125 entries (value = table index; the table at 0x01C33688); "none" is 124, not 123
  as the loading-screen study said.
- Three data fields use the type: the VO event, the ticket counter's percentage entries, the rank-level data.
- One central raise routine at 0x00637770, with 71 direct call sites and two forwarders (an AI path to the server VO
  system; the award pop-up on the client). Two VO system instances, server and client. Matching walks every loaded VO
  asset; no range check; a per-event pause throttles repeats.
- Confirmed raised: capture point won / lost, round won / lost, tickets mirror, soldier killed, avenge kill, vehicle
  killed, soldier fire, grenade throw, incoming grenade, spotted, enter vehicle, attack / defend focus points.
- Tickets-low and percentage events fire only if the level's ticket-counter data lists them (BF1943's at 20 % and
  80 %).
- A DLL carrier design: in a detour of the raise routine, when a client soldier-killed event fires and the DLL knows
  it was a headshot or roadkill, raise a spare event type with the same players. Spare values with no raise site:
  40, 41 and two AI-information values (values 1 and 3 are rejected: gadgets raise them).
- Rules: raise only on the owning thread, never with a null position, never cache player pointers across frames.
- **Open:** whether a server-side raise is audible on the in-process host; whether the server VO system loads the
  level's VO assets. A logging probe answers both.

## research/WW2_LANDING_GEAR_RE2_2026-11-14.md (2026-11-14)
Cleaned version (KB4, 2026-11-28): [clean/WW2_LANDING_GEAR_RE2_2026-11-14.md](clean/WW2_LANDING_GEAR_RE2_2026-11-14.md).

Part 2 of the landing-gear study: how BFBC2 drives an input-driven moving part each frame, and where the DLL can hold
a chosen input so the Corsair's and Zero's gear retracts.
- Rotating vehicle parts take their input from the rotation-body data's `RotationInput` field; DICE uses it on about
  4,700 parts.
- Each frame, for every part under a seat's node, the engine asks the seated player's input handler for that input's
  level and turns it into a torque, or a spring-back force below the reset threshold, on server and client. Folding
  while held and springing back on release is BF1943's behaviour, already present.
- Inputs 0-10 are analog; 11-48 digital bits (1.0 or 0.0) that reach the server in the client's input state.
- The clean hook point: the client's per-frame input routine right after the engine applies its input restrictions
  (the call at 0x81ADA8), so restrictions cannot clear the bit.
- An empty seat gets a static empty input, so the gear lowers when the pilot leaves.
- Chosen input: the second dynamic-gadget input (36), digital and unused in the air seat (fallbacks 34, 33).
- Plan: the converter remaps the gear parts' input to 36; a DLL latch toggles on a key press in a Zero or Corsair,
  checks BF1943's four limits (pitch and roll 20 degrees, height 60 m, speed 35) and writes the bit each frame;
  cleared on exit, death or level load. Height from a ground cast cached on the server AI tick.
- **Open:** the bit's arrival on the server; whether the seated soldier reacts to input 36; the units of the limits;
  the Zero's gear part count (6 or 8); gear-up collision; AI pilots never raise the gear.

## research/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md (2026-11-14)
Cleaned version (KB4, 2026-11-28): [clean/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md](clean/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md).

BF1943's repair stations, rearming and landing-gear data against BFBC2's vehicle health and damage code.
- BF1943's repair stations are data entities with a team, a repair value, an allowed-vehicles list and a ring-shaped
  area; the airfield stations change team with the airfield flag.
- The repair value's unit is unknown (about 36 s or about 7 s for a plane, depending on the reading).
- Rearming is not needed: plane bombs have unlimited magazines and reload in 10 s anywhere; machine guns run on heat.
- BFBC2 heals through negative damage: the vehicle's damage routine repairs parts and raises each health zone,
  clamped. The engineer's tool uses the same path.
- BFBC2's damage-area trigger never checks the sign, so a negative rate is a continuous repair zone and a negative
  duration keeps it running; it accepts the same ring geometry (70 of DICE's 89 damage areas use it).
- Plan (done 2026-11-14): each station becomes such a damage area (vehicles on, soldiers off, endless); a small DLL
  filter at the area test inside the apply loop (0x7283CB) enforces the station's team and allowed vehicles. The
  vehicle's team id is at offset +0x40 of the vehicle entity.
- Vehicle health: zones in the vehicle's health object (front, rear, left, right); overall health is the lowest zone
  fraction times the largest zone maximum.
- Landing gear: BF1943 uses a pilot-entry class that latches an input plus four conditions; BFBC2 has neither, so data
  plus a DLL latch (part 2).
- **Open:** the repair unit; which entity starts each station at round start; whether an empty vehicle carries its
  spawner's team; the ammo-box run time (only for limited-ammo maps).

## research/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md (2026-11-14)
Cleaned version (KB4, 2026-11-28): [clean/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md](clean/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md).

Part 1: the black loading screen on the Pacific War levels; part 2: multiplayer voice-over and Japanese call-outs.
- The MP loading screen takes the level description's Name, cuts it at its localisation-key suffix and loads a
  loading picture of that name from the on-demand awards bundles. Rome-era maps also play a Bink fly-through; Vietnam,
  BC1 and campaign-as-MP maps show only the picture.
- Root cause of the black screen: the WW2 descriptions used a literal title as Name instead of a localisation key, so
  no picture was requested.
- Stock pictures are 1280 x 720 DXT1 with one mip; BF1943's are 1024 x 512 32-bit console textures (decoded here by
  untiling). Plan: decode, scale and crop to 16:9, encode DXT1, install in the shared on-demand bundle, add a
  localisation key per map. No menu change needed.
- VO port: BF1943's trigger asset (74 events, 22 types) merged; ten types kept, four mapped to BFBC2 equivalents,
  eight dropped. Proposals: headshot, roadkill, vehicle repaired and soldier spawned through spare enum values a DLL
  raises; TNT lines on soldier fire with a weapon condition; flag-loss lines on lost capture point; win / lose lines
  through a per-level asset; parachute lines left out.
- The squad-order events reference voice persons neither game has (written as null); retargeting them to the Beach US
  / JP persons is safer.
- BF1943's Japanese-side lines exist in English and Japanese under the same 40 names; which plays depends on an
  untested lookup order. BFBC2 already ships Japanese soldier chatter from the campaign prologue (15 event types),
  usable for the bots; Vietnam's MP set is the optional US chatter.
- **Open:** which kept events BFBC2 raises (answered by the VO events study); which bank wins for colliding names;
  whether a null person condition matches every soldier or none.

## research/BFBC2_DECOMP_RESEARCH.md (2026-10-14 to 2026-10-31)
Cleaned version (KB4, 2026-11-28): [clean/BFBC2_DECOMP_RESEARCH.md](clean/BFBC2_DECOMP_RESEARCH.md).

The main reference for what was learned about the PC client by reverse engineering. It belongs with the private
decompiled database. Its sections:
1. Target and method: the build, its identity, the tools.
2. Imports and operating-system interaction: DirectInput as the core's load point, networking, web, registry and
   shell paths.
3. The engine settings registry: how named settings are looked up and cached.
4. Session and offline multiplayer: the menu command table and the call chain from "host local" to the in-process
   server, and the transport choice ([../../engine/network-offline.md](../../engine/network-offline.md)).
5. Menus (EA APT) and the UI manager: command dispatch, the menu engine interface, server-browser data.
6. Player profile and join: how the join message gets the name and clan tag.
7. Persistence: the unlock data, licence ids, stats get / set ([../../engine/persistence.md](../../engine/persistence.md)).
8. AI: the campaign AI's architecture and how it starts.
9. Navigation (Kynapse): the path-data files, the run-time pathfinder and the in-executable generator's licence gate.
10. Input, controllers and aim assist ([../../engine/input.md](../../engine/input.md)).
11. Data formats, with an addendum on the console Onslaught ports, the Mark V boat and the WW2 weapons.
12. Multiplayer levels and the spawn system.
13. Network behaviour: which EA services the client contacts and how OPFOR keeps everything on loopback.
14. Open questions: the aim-assist flag, generator sector-grid fields, seed choice, AI soldiers as players.

Its facts are now mostly carried by the suite's specification (`<suite>/spec/engine/`), which cites addresses in plain
language.
