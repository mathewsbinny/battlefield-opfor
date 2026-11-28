# Battlefield 1943: the Pacific War (era 2 planned)

**Status:** the four maps play in project-opfor-bfbc2's Pacific War mode (Wake Island first; Coral Sea in Air
Superiority, 2026-11-14). battlefield-opfor boots BF1943 with its native Xbox menu routed (bfo-fix, switchable) and
its own fonts; the boot hang after a resolution change was fixed in bfo-fix / bfo-fix2. In-game checks of many
recent features wait for in-game tests.

## Content (BF1943 XBLA)
85 bundles; levels Wake Island, Guadalcanal, Iwo Jima, Coral Sea (Air Superiority) and a tutorial (excluded by
ruling). Three kits per side in BF1943; the port uses BFBC2's four classes by the user's choice (US Marines against
the Japanese forces). DBX: 497 of BF1943's 515 classes exist in BFBC2; the 18 missing drive the DLL's hooks.

## Port status (2026-11-20, the 147-item gap analysis)
85 ported, 26 stand-in, 19 partial, 6 missing, 11 not applicable; core asset conversion about 90 %.

| Gap | Severity | State |
|---|---|---|
| G1 navmeshes and infantry / water bots on all four maps | critical | not started; WW2 navmesh planning **on hold** |
| G2 vehicle and fixed-wing AI (BFBC2 has no fixed-wing AI; blocks bot play on Coral Sea) | critical | not started |
| G3 the air raid and bunkers | high | built on branch `ww2/air-raid` (Wake loads with the raid classes registered), never run by a human; Guadalcanal and Iwo Jima bunkers not started; **on hold** |
| G15 awards, postcards, stamps, career | medium | decided (2026-11-15), not built |
| G22 the Dx9 shader port | deferred | **on hold** (planned 24-35 days) |

Other open items: mixed weapon sounds and unported front-end UI sounds; the hold-to-honk horn; unverified in game:
landing gear (a DLL latch), repair stations (negative-rate damage areas), Coral Sea flag capture from the air; one
crash after a plane death (0x00F30005) not reproduced; 11 `dbxport` defects; Havok w-lane errors; Wake's hut floor
missing (players fall through), seat alignment off, tripod and window MGs with null input concepts, team names
showing Vietnam's.

## Shaders
- Dx10 / 11 run BF1943's own shader code, translated from Xenos microcode by the suite. Dx9 kept DICE donor programs
  with BF1943 textures.
- CA0 (2026-11-27) found battlefield-opfor's installed BF1943 levels (written 2026-11-26) newer than OPFOR's: they
  contain Dx9 translations (Wake: 5,966 shaders from our compiler) and translated soldiers on Dx10 / 11. That
  contradicts the memory notes that Dx9 and soldiers are untranslated; provenance **to confirm** (SC1).
- Still donors: 82 hand-held weapon entries per level (6 translated), 42 Dx9 soldier entries, Wake water on Dx9 (mixed
  on Dx11), 4 rifle-grenade entries per level, vegetation and architecture stragglers.

## Menus and HUD in battlefield-opfor
- The default BF1943 main menu bundle was BFBC2's movie set re-skinned; the native Xbox menu is now routed. A hybrid
  bundle exists but the router could not load it (XBM0 K2, K2b).
- `pacific_menuConfig` is now carried into the bundle (bfo-fix2). The ported `ww2_common/ingame` bundle was replaced
  by a copy that lost Vietnam's HUD config, HUD root, icons, compass, tips and the tdm atlas (CA0 #4, **to confirm**
  fixed).
- XBM5 registers BF1943's Xbox bundle under its own name with its fonts and the Coral Sea / music / trial / tutorial
  mappings.

## Rulings
Standalone and opt-out; licence items on WW2 levels only; weapon balance by BFBC2's conventions; air raid exact;
tutorial excluded; awards with a separate career and BF1943's 50 ranks; WW2 kits only (no modern kits) in the AI
toolkit. See [../goals/pacific-war.md](../goals/pacific-war.md).

## Sources
- [../research/opfor/PACIFIC_GAP_ANALYSIS.md](../research/opfor/PACIFIC_GAP_ANALYSIS.md),
  [../plans/opfor/WW2_PORT_PLAN.md](../plans/opfor/WW2_PORT_PLAN.md),
  [../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md),
  [../research/opfor/README.md](../research/opfor/README.md) (the Wake reviews and WW2 audits).
- [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) (2026-11-24).
- [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md), [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md), [MC0 report](../research/rounds/MC0_REPORT_2026-11-27.md).
- `<suite>/spec/transforms/ww2.md` (XWW2-*), `<suite>/spec/formats/bf1943.md` (B43-*), `<suite>/spec/engine/persistence.md`
  (PERS-WW2-*).
- `<archive>/` (the retired native-client research: navigation built for the four maps, BF1943 movement values).
