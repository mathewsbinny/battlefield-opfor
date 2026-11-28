# Eras

battlefield-opfor runs five bodies of content in the BFBC2 PC engine. "Era" is the engine's game-mod value
([../engine/eras-and-game-modes.md](../engine/eras-and-game-modes.md)); Onslaught is a mode inside the BFBC2 era.

| Era | Source of content | Content | State (checked 2026-11-28, KB1) | Article |
|---|---|---|---|---|
| BFBC2 (era 0) | the user's PC install | 13 SP missions, 14 MP maps (Rome-era maps included) | stock; OPFOR's offline layer partly moved (MV0); bfo-fix3 closed four more groups (network guard, per-era user data, start queue, Rome DLLs no longer staged) | [bfbc2.md](bfbc2.md) |
| Vietnam (era 1) | the user's PC install (DLC) | 5 MP maps | offline on by default (2026-11-22); battlefield-opfor's gate is unconditional, a breach left alone under the licensing-deferred ruling (2026-11-27) | [vietnam.md](vietnam.md) |
| BF1943 / Pacific War (era 2) | the user's XBLA copy | 4 maps: Wake Island, Guadalcanal, Iwo Jima, Coral Sea (Air Superiority) | plays in OPFOR; boots in battlefield-opfor (mode 2 rides on engine mode 1 until GM2); bots, plane AI, the air raid (on hold), Dx9 shaders and the award engine open | [bf1943-pacific-war.md](bf1943-pacific-war.md) |
| BFBC1 (era 3 planned; era value 1 today) | the user's Xbox 360 disc | 8 Gold Rush MP maps, 7 SP missions | boots into gameplay; menus' console services, the Gunrack (GRK) and 3D minimap (MMAP), one map's shaders (SC1), VO and bots open | [bfbc1.md](bfbc1.md) |
| Onslaught (BFBC2 era) | the user's Xbox 360 files, plus a community mod for one map | 4 console maps, 1 mod map | ported; not played since the ports; OR13 (the last Rust stage) **issued**, its branch complete | [onslaught.md](onslaught.md) |

## Shared rules
- Never ship EA content; every era is built from the user's own copies.
- Never touch ownership checks (FLEXnet, copy protection, content checks). Vietnam is owned DLC, offline and on by
  default with `vietnam=0` to turn it off (2026-11-22).
- Premium items (SPECACT, Veteran, Limited Edition, kit packs) stay locked except where a ruling says otherwise (WW2
  licence items on WW2 levels).
- Each era's saves and settings are its own.

## Sources
See each article; the rulings are in [../decisions/README.md](../decisions/README.md).
