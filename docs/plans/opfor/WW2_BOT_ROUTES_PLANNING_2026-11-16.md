# WW2 bot routes: carriers, landing craft and planes (planning, 2026-11-16)

> Origin: project-opfor-bfbc2 `research/WW2_BOT_ROUTES_PLANNING_2026-11-16.md`, last changed in commit e57a425 2026-11-16, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** current: planning notes only, and nothing is built. WW2 navmesh planning is still **on hold** (the suite's ROADMAP, 2026-11-28). Its blockers (NavKit and Package-only levels, ww2_common's collision) were not re-checked. The planes ruling is in the decisions log (2026-11-16). Current truth: [the Pacific War era article](../../eras/bf1943-pacific-war.md), gap G1.

Planning notes only; nothing here is built or scheduled. The user is still planning bots for the Pacific War levels
(gap G1). Builds on the suite's `bfbc2-auto-navkit\research\CROSS_DOMAIN_ROUTES.md` (the boat meshes, the domain
graph and the route planner, tested offline on the stock island map ONS_MP_004) and on the 2026-11-15 finding that
stockmp's core authors an AI layer for a built WW2 level in memory, but the end-to-end run is blocked.

## Rulings so far (the user)

- **No modern kits on WW2 levels.** The AI tooling gets an explicit WW2 mode (WW2_US / WW2_JP kits, Package-only
  levels, ww2_common) that refuses modern kits there. Planning only: not started.
- **Planes are not transport (2026-11-16).** The Corsair and Zero are single-seaters. Bot pilots dogfight and fly to
  attack enemy targets on the island; no route takes a soldier ashore by plane, so the planner needs no planned
  air-to-ground leg for WW2.
- **Damaged planes (2026-11-16).** A bot pilot bails out by parachute when destruction is imminent, or chooses to fly
  back to its landing strip for repairs; after a bail-out it carries on as ground infantry with its squad (Plane AI
  below).

## What the planner already covers

- Walkable areas that are not connected on foot (a carrier deck and the island): the planner routes between them
  through vehicle legs, as between the stock map's islands.
- Ships as obstacles: the boat mesh treats a placed object's collision as blocking, so carrier hulls block.
- Boat-to-beach links, with DICE's 1.5 m wading depth.

## What the WW2 levels need

1. **Walkable data on the carrier decks.** NavKit has to sample the ported carriers' collision. This is the same
   blocker as the levels themselves: NavKit lists only the base game's level folders (not Package-only levels), and
   its offline sampler does not read ww2_common, which holds the BF1943 objects' collision. Without deck data a bot
   spawned on a carrier has no starting node.
2. **Choosing a spawn.** A plan starts from one given point today. WW2 bots choose between the carrier and the flags
   their team holds, so a plan needs several candidate starts, each with its wait (spawn and vehicle respawn timers).
3. **Boarding an LCVP on the carrier.** The LCVP hangs from the carrier and drops when its driver throttles (the
   DLL's boatrelease.cpp). Boarding is: claim a seat, wait for the drop, then start the boat leg at the drop point,
   not at a dock. A new enter transition, and an LCVP hull profile for navwater_mesh (draft, beaching depth, ramp).
4. **The LCVP's beach exit.** The ramp at the waterline, where the hull grounds. The existing shore links assume the
   patrol boat or jet ski; the LCVP's grounding depth and exit direction (forward, off the ramp) differ.
5. **Seats and squads.** The LCVP carries a driver and passengers: bots agree on one boat, and the driver waits for
   passengers (up to a limit) before launching. Seat claims are designed in CROSS_DOMAIN_ROUTES.md section 4, not built.
6. **A role layer above the planner.** The planner picks the fastest mix of legs; WW2 needs a decision first:
   - pilots: take a plane to dogfight and attack island targets (plane AI, gap G2; no planned routing to shore); a
     pilot who bailed out becomes infantry where it lands;
   - infantry on a carrier: take an LCVP (or wait for one) to a beach, then walk;
   - infantry ashore: walk, or take a land vehicle, as on the stock maps.

   Vehicle availability and risk (anti-aircraft fire, beach defences) feed this choice; the risk costs are designed
   in CROSS_DOMAIN_ROUTES.md section 3, not built.
7. **The DLL side.** Loading the side files, A* on the boat mesh, steering the LCVP by input, claiming seats, and the
   game's enter-vehicle action for bots (not yet found).

## Plane AI (separate from routing)

Dogfighting and attack runs on island targets belong to the vehicle and plane AI (G2): BFBC2 has no fixed-wing AI
basis (its navigation types are NTNone, NTGround and NTHelicopter). The plane AI needs flight control, target choice
(enemy planes, then ground targets: vehicles, flags' defenders, the air-raid targets where they apply) and a safe
altitude field (terrain, tall objects, BF1943's combat-area ceiling). Taking off from the carrier and the airfields is
part of it.

**Damage: bail out or return to repair (the user, 2026-11-16).** A bot pilot watches its plane's health and must
not ride it down:
- **Bail out** when the damage is too high and destruction is imminent: exit and parachute (BFBC2's parachute, S12).
- **Or return to repair**: fly back to its side's landing strip (the carrier or an airfield with a repair pad, S5) and
  land there to heal. The choice weighs at least the plane's health and how fast it is falling, the distance and
  flight time to the nearest friendly repair pad, enemies in the air near it, and altitude (enough height to open a
  parachute). Where it would land matters too: over the sea a bailed-out pilot ends up swimming.
- **After a bail-out the pilot is infantry.** It lands under its parachute and carries on as a regular ground soldier:
  it rejoins its squad's orders and plans from where it lands (a run-time start point for the infantry planner; over
  water, swimming to the nearest shore link first). This is the one air-to-ground step WW2 needs: an emergency exit,
  never a planned transport leg.

What this needs that does not exist yet: reading the plane's health from the DLL (the air-raid branch already lists
the bombers' health read as unresolved), the exit action for bots, the parachute's descent and drift, a repair-pad
list per level with its team (repair.cpp keeps each station's team and allowed vehicles), and landing (approach,
touch-down, taxi to the pad) for a return.

## Rough order

1. Walkable data for the decks and the island (the NavKit fixes already planned).
2. The LCVP profile, its boarding (drop) and beach-exit steps.
3. Choosing among spawns.
4. The DLL: boat steering and seat claims.
5. The role layer.
6. Plane AI (G2), independent of the routing work.

Guadalcanal, whose bases are on land, needs none of 2-5 and stays the first candidate.
