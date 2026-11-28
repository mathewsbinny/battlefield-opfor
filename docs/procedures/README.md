# Procedures

Step-by-step procedures. Each states the tools and repository it was written for; procedures from
project-opfor-bfbc2 describe that project's game copy and Python tools, and are kept as the record until
battlefield-opfor has its own (built on the suite's installer and xenolith's pipelines).

| Procedure | For | Status |
|---|---|---|
| [ONSLAUGHT_PROCEDURE.md](ONSLAUGHT_PROCEDURE.md) | importing the community mod's three Onslaught maps into project-opfor-bfbc2's game copy: registration, sector offsets, the AI template per level (2026-10-15 to 2026-10-21) | historical (KB1 note, 2026-11-28); the console ports and their install moved to the suite (OR5, OR9-OR12; OR13 **issued**, with the Napisal-level fixes in Rust) |
| [dev-start-trigger.md](dev-start-trigger.md) | starting a level directly for a test with the `[dev]` trigger in `config/opfor.ini` (battlefield-opfor's host) | **written** (KB1, 2026-11-28), static only |

Procedures still to write (from the sources, by a later KB round; checked 2026-11-28):
- Installing battlefield-opfor from a clean BFBC2 install (`Setup.exe`), and what it stages.
- Porting BFBC1 and BF1943 with `Setup.exe` / `opfor-cli` / `xenolith.exe`.
- Authoring a stock-MP bot layer: [../engine/ai-navkit.md](../engine/ai-navkit.md#stock-multiplayer-maps) (the former
  `STOCK_MP_AI.md`, folded there in KB1).
- Extracting the console aimer from the user's own disc: [../engine/input.md](../engine/input.md#the-games-aimers-decoded-from-each-games-data)
  (the former `CONTROLLER_AIM_ASSIST.md`, folded there in KB1).
- Registering a new level: [../engine/bundles-registration.md](../engine/bundles-registration.md).
- Choosing where user data goes (`[paths] userdata`, the per-era folders):
  [../engine/persistence.md](../engine/persistence.md).
