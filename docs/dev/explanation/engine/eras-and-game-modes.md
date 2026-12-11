# Eras and game modes

**Status:** **written**, **static only** (GM0, GM1, GM4, 2026-11-27); checked 2026-11-28 (KB1). The engine patches
it describes (GM2) and the era data sets (GM3) are **queued**.

## Current truth

### Game modes
- DICE ships 10 `GameModeData` partitions with 5 mode ids: `conquest`, `rush` (Gold Rush), `squadrush`, `tdm` (squad
  deathmatch) and `singleplayer`, and 4 matchmaking query ids. Vietnam reuses BFBC2's ids. Mode asset names include
  the `nam*` variants.
- The executable compares the mode id with five literals at 26 sites. A mode-kind object distinguishes Squad
  Deathmatch, Squad Rush and "the rest".
- The query id decides the stats category; the menu catalogue is keyed by mode id; the persistence template is SP or
  MP only.
- **A new mode is data:** a cloned mode partition with a stock query id. A new mode id needs code only for its own HUD
  and loading behaviour.
- Console Onslaught is Conquest-style flag capture with the mode id `onslaught`; OPFOR makes the UI's "conquest"
  check also accept "onslaught". BF1943's Air Superiority has no mode entity in BF1943; OPFOR adds one.

### Eras (the "game mod")
- The engine holds one era value in the UI manager (current at +0xC8C8C, requested at +0xC8C90). In code only two
  values exist: 0 BFBC2 and 1 Vietnam.
- The era follows the loaded level's `MatchmakingModID` tag. There is no profile setting for it (an older rule that
  said so was corrected). The tag parser at 0x8FF330 produces only 0 or 1.
- The setter at 0x75FCB0 stores the era, posts presence, reloads the menu configuration and sends `gameModChange`.
  Switching to Vietnam passes a sign-in gate.
- DICE's main_nav movie already has frames for four eras (`BFBC2`, `BFBC2Nam`, `BFBC2Beach`, `BFBC2143`); the movies
  read `extern.gameMod` only as "1 or not".
- The field is a plain dword and no array is indexed by it. Only two sites use an 8-bit immediate bound, so up to 125
  eras are possible. The tag builders copy 3 or 7 bytes, so a tag of another length needs a code cave. The launcher
  pipe (`expansion`) sets only era 0 or 1.

### The native-era design (ruled 2026-11-27)
| Value | Era | Tag | Label |
|---|---|---|---|
| 0 | BFBC2 | `BC2` | `BFBC2` |
| 1 | Vietnam | `VIETNAM` | `BFBC2Nam` |
| 2 | BF1943 / Pacific War | `PACIFIC` | `BFBC2143` |
| 3 | BFBC1 | `BC1` | `BFBC2Beach` |

- GM1 made a decision for each of the 33 + 8 instructions that read the era: eras 2 and 3 act "as 0", "as 1" or get
  their "own" behaviour. That is 45 patch ranges, each checked against a digest by the suite's probe before writing.
- The parser must learn the new tags; the setter clamps to 0-3; eras 2 and 3 switch without Vietnam's sign-in gate
  (a 15-byte cave). Vietnam's 10 licence-check ranges stay byte for byte; eras 2 and 3 have no entitlement gate, so
  the WW2 level descriptions drop `Licenses nam`.
- Per era: four name tables (menu config, HUD config, tips, icon set) and a `UISharedConfigAsset` chosen at the slot
  reads.
- The "new item" tracker keys on page (Awards 0, MenuUnlocks 1, MenuUnlocksVietnam 2, Store 3): era k >= 2 uses page
  k + 2.
- GM4's design: a host-owned era table, one row per era (tag, label, resources, tracker page, policy), which GM2's
  patches read. A fifth era is then mostly data. Online matchmaking should keep sending `BC2` for unknown eras.

### battlefield-opfor today (main, 2026-11-28)
- `ModeId` values, menu codes and the hub layout disagree on BF1943's and BFBC1's numbers (XBM0 K5): `opfor-vfs`'s
  ModeId 2 / 3, the host's `menu_code()` 3 / 4, hub layout "2" / "4". Still so on main.
- The host's parser detour (0x8FF330) forces the active era on every level (ERA-OPF-2) when the hub is not active,
  which is always once a mode is selected. HK1 (**issued**, HK1a-3) makes it parse each level's own tag instead
  (`BC2` 0, `VIETNAM` 1, `PACIFIC` and `BC1` on their base).
- BF1943 and BFBC1 still run under the era value 1, so the engine asks for Vietnam-named assets. Since bfo-fix3
  (c85202f, CA0 #1 / #3) the host points mode 1's HUD config push (0x7584AD), minimap icon loads (0x775D1F /
  0x775D24) and tips pointer (0x751BC2 / 0x7776EA) at the active era's names from its mode table: BFBC1 gets BFBC2's
  stock `hudConfig`, `icons0` / `icons_data` and `GameTips`; BF1943 kept Vietnam's HUD config and icon sets with its
  own Pacific tips. Fix round 4 (**issued**, 4f4a663) gives BF1943 its own `hudConfig` and icon set. The menu config
  redirects (BFBC1's `menuConfig`, BF1943's `pacific_menuConfig`) landed in bfo-fix2. These are stopgaps until
  GM2 / GM3 give each era its own value and data.

## Sources
- `<suite>/spec/engine/gamemodes.md` (GMD-*, ERA-* from GM0, 24 rules), `<suite>/spec/engine/eras.md` (ERA-NAT-*,
  ERA-SITE-*, ERA-UI-*, ERA-LIC-2 / 3, ERA-RISK-*; GM1, 21 rules), `<suite>/spec/engine/eras_n.md` (ERA-N-1 to 13;
  GM4), `<suite>/spec/engine/levels.md` (LVL-*), `<suite>/spec/engine/onslaught.md` (ONS-*).
- `<suite>/spec/probes/gamemodes.py` (the digest probe).
- `<suite>/rust/BENCHMARKS.md` "GM0", "GM1", "GM4"; `<suite>/ROADMAP.md` rows GM0-rest, GM2, GM3.
- [WW2_THIRD_MODE.md](../../../research/opfor/WW2_THIRD_MODE.md) (2026-11-06), [AIR_SUPERIORITY_RE_2026-11-14.md](../../../research/opfor/AIR_SUPERIORITY_RE_2026-11-14.md).
- [XBM0 report](../../../research/rounds/XBM0_REPORT_2026-11-27.md) (K4, K5), [CA0 report](../../../research/rounds/CA0_REPORT_2026-11-27.md) (#1 to #4).
