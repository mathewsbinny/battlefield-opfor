# Eras

battlefield-opfor runs five bodies of content in the BFBC2 PC engine. "Era" is the engine's game-mod value
([../engine/eras-and-game-modes.md](../engine/eras-and-game-modes.md)); Onslaught is a mode inside the BFBC2 era.

| Era | Source of content | Content | State (checked 2026-11-28, KB1) | Article |
|---|---|---|---|---|
| BFBC2 (era 0) | the user's PC install | 13 SP missions, 14 MP maps (Rome-era maps included) | stock; OPFOR's offline layer partly moved (MV0); bfo-fix3 closed four more groups. **VR3 live run (2026-11-28): the campaign (SP_01 to the pause menu and back) and the dev-triggered multiplayer round pass with clean exits**; Offline Matches' JOIN GAME still crashes (A1) | [bfbc2.md](bfbc2.md) |
| Vietnam (era 1) | the user's PC install (DLC) | 5 MP maps | offline on by default (2026-11-22); battlefield-opfor's gate is unconditional, a breach left alone under the licensing-deferred ruling (2026-11-27). **VR3 live run (2026-11-28): Vantage Point (dev trigger) deploys, spawns and exits cleanly** | [vietnam.md](vietnam.md) |
| BF1943 / Pacific War (era 2) | the user's XBLA copy | 4 maps: Wake Island, Guadalcanal, Iwo Jima, Coral Sea (Air Superiority) | **2026-12-07 (BF43-ERA):** two product eras on this engine era: `bf1943` (BF1943 Vanilla) and the optional `bf1943plus` (BF1943+, an overlay holding only its differences, own career). Plays in OPFOR; boots in battlefield-opfor (mode 2 rides on engine mode 1 until GM2). **VR3 (2026-11-28): the native menu rows have text, but Wake still crashes in the load** (FIX7a in progress); bots, plane AI, the air raid (on hold), Dx9 shaders and the award engine open | [bf1943-pacific-war.md](bf1943.md) |
| BFBC1 (era 3 planned; era value 1 today) | the user's Xbox 360 disc | 8 Gold Rush MP maps, 7 SP missions | **2026-12-03:** the menu handshake works live (FIX7b); the level crash at 0x547FFB survived FIX7b, and the 2026-12-01 / 02 converter and guard work reports 15/15 BFBC1 levels verified (not re-checked by the audit; see the era page); the console services, the Gunrack (GRK) and 3D minimap (MMAP), one map's shaders (SC1), VO and bots open | [bfbc1.md](bfbc1.md) |
| Onslaught (BFBC2 era) | the user's Xbox 360 files, plus a community mod for one map | 4 console maps, 1 mod map | ported; **VR3 (2026-11-28): ONS_MP_002 hangs in the level load**, cause found and fixed in code by FIX7b (the levels' base bundles were not copied; not yet proven live); OR13 (the last Rust stage) **issued**, its branch complete | [onslaught.md](onslaught.md) |

Open work per era, with its task codes, is in the generated task list [../tasks/TASKS.md](../../../tasks/TASKS.md).
Which menu path reaches which level, and how a level gets registered: [level-reachability.md](../../reference/level-reachability.md)
(MENU-09, 2026-12-04).
The render audit of the BFBC1 and BF1943 ports (2026-12-04) is [render-audit-2026-12-04.md](render-audit-2026-12-04.md).

## Shared rules
- Never ship EA content; every era is built from the user's own copies.
- Never touch ownership checks (FLEXnet, copy protection, content checks). Vietnam is owned DLC, offline and on by
  default with `vietnam=0` to turn it off (2026-11-22).
- Premium items (SPECACT, Veteran, Limited Edition, kit packs) stay locked except where a ruling says otherwise (WW2
  licence items on WW2 levels).
- Each era's saves and settings are its own.

## Sources
See each article; the rulings are in [../decisions/README.md](../../../decisions/README.md).
