---
title: DICE AI and path data
type: explanation
audience: developer
status: current
owner: bots
last-reviewed: 2026-12-11
---
# DICE AI and path data

This page explains how DICE's own AI runs inside the BFBC2 PC client, what a level must hold for it to fight, and
how bfo gives it path data on the campaign, Onslaught and BFBC1 levels. Read it before you change the AI runtime
switches, the stock-multiplayer bot layer or a navmesh install step.

## The problem
BFBC2's PC client contains DICE's complete campaign AI, but every stock multiplayer level switches it off and ships
no path data for it. The AI also depends on Kynapse, a middleware whose path-data generator cannot run in the
shipped game. bfo needs DICE AI where DICE used it (the campaign, Onslaught, BFBC1's levels) and needs path data for
levels where DICE shipped none.

## How it works

### The AI in the client
- **The level switch.** The server's level load (0x574FB0) tests the level's `HasAI` byte (level data +0x3AE) at
  0x575046. Only when it is set, and `Server.IsAiEnabled` is true, does it run the AI's init (0x5B33C0), its
  set-active (0x5958F0) and the path-data world (0x5AF5F0) (AI-START-1). Every stock multiplayer level has `HasAI`
  false (AI-NEED-1).
- **One Kynapse world per pathfinding type** the level lists, usually infantry and vehicle (AI-START-3). Each is
  configured from the level's own assets: `SectorOffsetX` / `SectorOffsetZ` from `Precomputed/<type>/SectorOffsets`,
  `SectorSize` from the type's `SubgraphBoxSize` (100), `SectorOverlap` from `DistEdgeMax` (15 m infantry, 50 m
  vehicle) (KYRT-CFG-1).
- **No generator.** Kynapse's generator is compiled in (its driver 0xF299A0 has no caller), and its map builder asks
  for a developer licence the game lacks (AI-KY-2). Path data must come from DICE's files or from our own tools.
- **The AI frame.** The bot scheduler (0xE6DCE0) runs sensing, decisions and behaviours per bot, time-sliced, each
  under its own budget; urgencies choose a goal (BOT-RT-4, BOT-RT-8). Every player has an AI proxy; a human's is a
  Kynapse obstacle (BOT-RT-5).
- **The control boundary.** A bot is a server player with the AI flag. Its AI input object (built at 0x5A7F00) owns
  an `EntryInputState` and pushes it each frame (0x6234B0), exactly as a remote human's input is applied. Aim, stance,
  weapon slot, sprint and seats are set directly on the soldier (BOT-CTL-1 to BOT-CTL-3, BOT-CTL-8).
- **What DICE's AI never does** (BOT-CMB-4, BOT-VEH-3, BOT-SQD-3, BOT-GS-1): read game-mode state (capture points,
  M-COMs, tickets), board a vehicle (bots are seated at spawn by their spawner), revive, heal, resupply, repair, use
  class gadgets or share out objectives. No order class is a game-mode objective (AIO-MODE-1).
- **Mode state.** Bots in a capture area count like humans (BOT-GS-5). A bot's death costs a ticket or a Rush life;
  its revive gives it back (BOT-GS-6 to BOT-GS-8). **Static only.**
- **Difficulty.** A multiplayer session's AI difficulty is a field of the session (+0xC8, set by its constructor
  0x561C10), Normal by default. The multiplayer start carries none, so offline matches run at Normal unless a
  campaign level ran earlier in the same session (BOT-DIF-4).
- **Scoring.** The scoring flag is set by the join handler (0x865D70) only with 4 or more clients. With the host's
  offline-scoring patch (MOD-PATCH-1) a human's kill of a bot scores; bots never earn score (BOT-SCO-1 to BOT-SCO-3).
  See [persistence](persistence.md) for what the career keeps.
- **Known AI crashes** (AI-CRASH-1 to AI-CRASH-4): the AI's sphere query walks the static cull tree (0x56C4E0); the
  AI start can wait for a resource that never loads; an AI level needs the server's static-group physics; unsorted
  path data crashes the game on exit (fault 0x401090). The host's guards for them are listed in
  [host patching](../../../engine/host-patching/README.md).

### What an AI level holds
DICE drives its AI through orders in the level data. There are fifteen order classes (`AreaOrderEntityData`,
`PatrolOrderEntityData`, `SearchAndDestroyOrderEntityData`, follow, aim, change-readiness and others; AIO-CLS-1). An
order names its spawners and squads (AIO-ASN-1), runs when its `IssueOrder` event fires from the level's event graph
(AIO-EVT-1, AIO-EVT-2), and weighs squad behaviours through one `OrderReadiness` per order type (AIO-RDY-1,
AIO-RDY-2).

Every level where bots were seen to fight has these five things (AI-NEED-2):
1. `LevelData.HasAI = true`.
2. `PathfindingTypes` naming the infantry and vehicle settings (empty on every stock multiplayer level).
3. Path data for each type, with its `SectorOffsets`. Without them Kynapse assumes (0, 0), and route requests
   outside sector (0, 0) fail.
4. Enabled AI spawners (`SSAiPlayer`) with a real AI template and a kit. The `DefaultSoldier` placeholder has a
   combat field of view of 0, so its bots aim and never fire. DICE's campaign grunt template
   (`SpawnTemplate_Enemy_Grunt`, with `Enemy_Grunt_Sense` and `Enemy_Grunt_Bhv` from `sp_common`) fires. A
   multiplayer level loads `mp_common`, not `sp_common`, so the template is packed into the level's own bundles
   (AI-NEED-3).
5. Orders at the objectives (area orders at Conquest flags and Rush M-COMs) that name those spawners.

A bot reaches only what the route graph connects to the main network. A spawn or an objective on another island is
out of reach (AI-NAV-1).

### Kynapse path data (`pathdata.hpd`)
There is one file per level and pathfinding type, in 100 m sectors. Each sector holds a **route graph** (the nodes
and edges the search runs on) and a **runtime mesh** (walkable areas inside tiles, with outlines, portals, step lines,
step cells and neighbour links). The runtime mesh resolves points, tests straight moves and crosses sector borders.
Every byte is explained (KYM-REC-1):
- the format: `<suite>/spec/formats/hpd.md` (HPD-*, KYM-*);
- its meaning: `<suite>/spec/formats/kynapse.md` (KYN-*);
- what the runtime reads, resolves, searches and ignores: `<suite>/spec/engine/kynapse_runtime.md` (KYRT-*).

A go-to request is computed at once. "True" means the request was taken, not that a route exists (AI-KY-3). Path data
describes the intact level; destruction is handled by dynamic edges and a local obstacle layer (HPD-RT-2, KYRT-DYN-1,
KYRT-DYN-2).

**BFBC1's path data** is Kynogon HPD v1. xenolith's `upgrade-hpd` (`engines/frostbite/src/bfbc1/hpd.rs`) converts it to the v2 layout BFBC2 reads (nodes kept, edges compacted from 20 to 12 bytes), and Setup's `bfbc1-navmeshes` step (`opfor-cli bfbc1-navmeshes`) runs it on the user's BFBC1 disc image and writes each level's `SectorOffsets`. That BFBC2's runtime routes on the converted files is **static only**: the converted layout matches the v2 reader, but no game session has measured routes on them.

### Where bfo's path data comes from
| Levels | Path data | Install step |
|---|---|---|
| BFBC2 campaign, Onslaught | DICE's own files | none (stock, or ported with the level) |
| BFBC1 | BFBC1's files, upgraded from v1 to v2 | `bfbc1-navmeshes` |
| BF1943 | built per level, with `PathfindingTypes` and `SectorOffsets` wired in | `bf1943-navmeshes` |
| BFBC2 stock multiplayer | built per level, infantry and vehicle, by the suite's `k-navbuild` | `mp-navmeshes` |

The steps are in `crates/opfor-cli/src/install.rs`. The NavKit-style builder (`k-navbuild`) is being replaced by
causeway, which builds the navigation data for bfo's own bots; see
[bot navigation](../../../architecture/causeway-navigation.md).

### The stock-multiplayer bot layer
`opfor-cli` authors DICE AI into stock multiplayer levels without touching `engine/`. The suite's rules for the layer
are `<suite>/spec/transforms/stockmp.md` (XSMP-*).
- `author-stockmp-ai --level <level> [--bots-per-team 8]` writes the layer (`HasAI`, `PathfindingTypes`, AI
  spawners with the grunt template, area orders at the objectives) into the level's bundle under `modules/`.
- `apply-sector-offsets --bundle <level-00.fbrb> --level <LEVEL> --hpd <PathData.hpd> [--layer Infantry|Vehicle]`
  writes `SectorOffsets.dbx` from the minimum sector of a path-data file.
- `apply-ai-template --bundle <level-00.fbrb> [--pack-grunt]` swaps `DefaultSoldier` for the grunt template.
- Setup's `mp-bots` step runs the authoring for the multiplayer levels after `mp-navmeshes`.

All of it runs in process through xenolith's `x360-frostbite` crate (`crates/opfor-cli/src/games/bfbc2/stockmp_ai.rs`).

### Research switches
`config/opfor.ini` `[dev]` holds three switches, read by `crates/opfor-bots/src/ai_runtime.rs`:

| Key | Effect |
|---|---|
| `force_ai = true` | sets `HasAI` at the 0x575046 test |
| `sector_offsets = X,Z` | replaces zero sector offsets at 0x00F20B48 / 0x00F20BB0 |
| `unit_counters_dump = true` | logs per-pathfinder requests, successes, failures and distance to `user/logs/opfor_host.log` every `unit_counters_interval_s` seconds (default 60) |

The patch-site table marks the two `force_ai` sites for retirement, because a data patch of the level does the same
([probes](../../../engine/host-patching/probes.md)).

## Design choices
- **DICE's AI where DICE used it.** The campaign, Onslaught and BFBC1 keep DICE's AI and DICE's (or converted) path
  data, because that is the faithful behaviour. bfo's own bots, with their own decision layer, run where DICE shipped
  no AI; see [bots](../../../engine/bots.md).
- **Data patches over code patches.** Turning the AI on through the level's data (`HasAI`, spawners, orders) is
  preferred to forcing it at run time. The `[dev]` switches are for research only.
- **No Kynapse generator.** The generator needs a developer licence. bfo never bypasses a licence check, so path data
  comes from DICE's files, from conversion or from our own builders.

## Limits
- **Vehicles and aircraft.** DICE ships an infantry and a vehicle world on 12 of 13 campaign levels and on every
  Onslaught level; no level ships a boat or air world, and DICE has no fixed-wing AI. Every playable stock helicopter
  has helicopter AI data, but its driver seat is flagged invalid for AI. **Static only.**
- **Air spawns are parachute drops.** The 80 to 110 m high alternate spawns on `mp_008`, `mp_008cq`, `mp_012gr` and
  `mp_sp_002gr` belong to a soldier spawner whose spawn event ends at a parachute trigger. No multiplayer spawn point
  seats a soldier in a vehicle (929 of 929 have an empty vehicle list).
- **Open reverse engineering.** `<suite>/spec/engine/bot_ai.md` lists what is still unknown: the AI input object in
  a running game, the M-COM's armed state, the order and squad runtime beyond `IssueOrder`, who sets the seat-entry
  request, and the combat fire path.

## See also
- Spec: `<suite>/spec/engine/ai.md` (AI-*), `<suite>/spec/engine/bot_ai.md` (BOT-*),
  `<suite>/spec/engine/kynapse_runtime.md` (KYRT-*), `<suite>/spec/model/ai_orders.md` (AIO-*),
  `<suite>/spec/transforms/stockmp.md` (XSMP-*).
- Code: `crates/opfor-bots/src/ai_runtime.rs`, `crates/opfor-bots/src/hpd_nav.rs`,
  `crates/opfor-cli/src/games/bfbc2/stockmp_ai.rs`, `crates/opfor-cli/src/install.rs`.
- [Bots](../../../engine/bots.md), [bot navigation](../../../architecture/causeway-navigation.md).
