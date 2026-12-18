---
title: 0019. The mouse aims as BFBC2 PC in every game; a pad aims as each game's console original
type: decision
audience: developer
status: accepted
owner: input
last-reviewed: 2026-12-12
decided: 2026-12-12
---
# 0019. The mouse aims as BFBC2 PC in every game; a pad aims as each game's console original

## Context
Aiming in the engine is tuned by `HaloAimerData` instances (`Objects/Soldiers/Common/DefaultHaloAimer`, 7 instances
with DICE's GUIDs): turn speeds, the input curve, acceleration and the `Suck*` aim-assist terms. Each game has its own:

- BFBC2 PC: retail `mp_common` has yaw 50 / 105 (SHA-1 b80b4163). DICE's last PC patch overrides it from 42 of the
  56 stock level patch bundles (`Package/levels/<level>/level-00.fbrb`) with yaw = pitch = 5000 on all 7 instances
  (SHA-1 59602e7a). The other 13 patch bundles (`bc1_harvest_day_*`, `bc1_oasis_*`, `mp_sp_002*`, `mp_sp_005*`)
  carry none, so those stacks keep the retail 50 / 105.
- The Xbox 360 games have stick-scale speeds (1.5 to 4.5) and their own curves and assist: BFBC2 Xbox, Onslaught
  (title update u3's `mp2_common`), BF1943 (`beach/defaulthaloaimer` plus `defaultknifehaloaimer` for the bayonets),
  BFBC1 (2 instances, no `ZoomedInputPolynomial`).

BF1943 and Onslaught have no PC data of their own. FIX-01 had dropped their module copy of the aimer, which left them
on the retail 50 / 105 while BFBC2's own levels play 5000. One `config/opfor_console_aimer.ini` held a single pad set
for every game. On 2026-12-12 the user ruled: "mouse aim between all three games should be at bfbc2 settings. for
controller lets stick with their console original values."

Two more rulings followed the same day (round PAD-AIM-ERA-2): "Mouse on BFBC1 should use BFBC2's setting if it will
be read and registered the same", and "Setup can ask for console copy" (the BFBC2 Xbox 360 copy for BFBC2's pad set).
BFBC1 is read and registered the same (**static only**): it runs in the same engine; its own Xbox aimer partition is
not installed (console copies of PC-owned partitions stay out of the ported bundles), so its weapons' references
(`defaulthaloaimer/467d18bb` and `/bf54914a`) resolve to BFBC2 PC's own instances of the same `HaloAimerData` class;
and the aimer math 0x626540 (callers 0x629E10, 0x62A080) reads only that instance's fields, with no game mode or era
check.

## Decision
- **Mouse.** BF1943's `ww2_common`, every Onslaught level and every BFBC1 level carry BFBC2 PC's aimer as the player's
  BFBC2 has it on its stock levels: the DICE-patched copy, read from the player's own `Package/levels` patch bundle
  (`opfor-cli patch-module-aimers`, run by the BF1943 and BFBC1 era parity and the Onslaught and BFBC1 ports). On an
  install without the patch bundle the entry is left out, so `mp_common`'s retail copy serves, as it does for BFBC2
  there.
- **Pads.** Each console game has its own aimer set, written from the player's disc at Setup and never shipped
  (`opfor-cli extract-console-aimer --set` / `extract-console-aimers`, `opfor_vfs::AimerSet`):
  `config/opfor_console_aimer.ini` (BFBC2 Xbox `mp_common`, from Setup's optional BFBC2 Xbox 360 input: the disc
  image, an extracted folder or the bundle; install step `console-aimers`), `_bf1943.ini`, `_onslaught.ini`,
  `_bfbc1.ini`. A
  section per PC instance takes the console instance of the same GUID. BF1943's knife aimer sits on the PC instance
  `CE2E9E89`, which no BF1943 weapon uses, and BF1943 Vanilla's bayonets and Japanese wrench point at it (`era-tags`),
  as BF1943's point at the knife aimer. For a GUID a game lacks, BF1943 and BFBC1 use their primary instance.
- **Choosing the set.** The engine host loads every set it finds and picks one per session: by era (Vietnam plays
  BFBC2's, BF1943+ plays BF1943's) and, in BFBC2's era, by level (`ONS_` levels play Onslaught's). A game whose set
  was not extracted uses BFBC2's.

## Consequences
- A pad gets each game's own speeds, curve, acceleration and assist; the mouse gets the same turn limit in BFBC2,
  BF1943, Onslaught and BFBC1.
- BF1943 Vanilla's weapon references now follow BF1943's own aimer choice (M1911A1 on the pistol aimer, the
  shin-gunto on BF1943's melee instance `94577843`, the bayonets and Japanese wrench on the knife slot). BF1943+
  keeps the rebuild's references.
- The live instances are still matched to sections by address order: DICE's patched copy makes all 7 look the same.
- One BFBC1 weapon carried a console aimer of its own: `us_rif_xm8` (in `sp_01_greenacres` only) points at an
  inline `HaloAimerData` with Xbox stick values (1.4 / 0.5). `patch-module-aimers` now points it at BFBC2 PC's shared
  `defaulthaloaimer/467d18bb` like every other BFBC1 rifle (TRAIN8-PREP, within the aim ruling), so the mouse turns
  at 5000 with it too and a pad takes the BFBC1 set's values for that instance.
- Without the BFBC2 Xbox 360 copy in Setup, `opfor_console_aimer.ini` is not written and BFBC2's pads keep the PC
  aimer, as before. Setup copies only `mp_common`'s `level-00.fbrb` from the copy (disc image, Games on Demand copy
  or STFS package) into `work\bfbc2\extracted`.

## Alternatives considered
- **Keep FIX-01 (retail 50 / 105 for BF1943 and Onslaught).** Rejected: BFBC2's own stock levels play 5000, so the
  mouse would differ between the games.
- **Write the console speeds into the PC data.** Rejected: the PC aimer also carries the mouse turn, so stick-scale
  speeds would cripple the mouse.
- **Add a PC copy of BF1943's knife partition.** Rejected: an eighth instance identical on PC would make the
  address-order match of the live instances ambiguous; the unused 7th instance carries the knife values instead.
