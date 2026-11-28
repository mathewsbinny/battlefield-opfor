# MV0: what project-opfor-bfbc2 still has that battlefield-opfor needs (2026-11-27)

> Summary of [MV0 report](MV0_REPORT_2026-11-27.md) (read-only). Every finding and ranking is kept.
>
> **KB1 (2026-11-28):** the later status of each ranked item is in the move list's last column, from
> battlefield-opfor's main (bfo-fix3, merged 2026-11-27 as 4036e32) and the rounds still open (HK1, fix round 4).
> Licensing (items 2 and the licence half of 5) is deferred to the end of the project by the user's ruling.

## Headline findings
1. **The Winsock network guard never applies:** BFBC2Game.exe imports Winsock by ordinal (41 imports) and the host's
   PE loader passes ordinal imports through without its override. Only `WinHttpConnect` is guarded. OPFOR matched by
   resolved address. The top fix.
2. **The Documents redirect probably misses `SHGetSpecialFolderPathA`;** also missing: the registry redirect to the
   user hive, the "-OPFOR" suffix on mutex and event names, the window-name lookup, the first-use copy of settings and
   bindings, `[paths] userdata`.
3. **Licence ruling breach:** every licensed item granted in every era (SPECACT, Veteran, Limited Edition, kit packs,
   Vietnam), and all five promo bits set whether or not redeemed. OPFOR: `nam` only with the opt-in, licence items only
   on WW2 levels, premium locked.
4. **No start-queue hook (0x951E00):** OPFOR applied the per-level licence decision and the persistence / Onslaught
   level start to every queued start; the developer trigger is gone too.
5. **Engine guards:** several missing (and log-and-continue hooks, exit logs); some gated to BF1943 / BFBC1 so the
   BFBC2-era Onslaught ports lose them.
6. **Credits:** no CREDITS or LICENSE file (both added since: [../../CREDITS.md](../../../CREDITS.md), `LICENSE`, bfo-fix3).
7. **Content copied from OPFOR's game copy:** BF1943 20 bundles (690 MB) with stale install markers; Onslaught 20 files
   (430 MB); Vietnam 31 stock DLC files (acceptable only if Setup re-stages them).
8. **OPFOR's 12 BFBC2 menu patches are applied nowhere:** the BFBC2 blade shows the stock menu with its online login.
9. **Other:** ini keys read by no code; `opfor-dll` duplicates the host and is a pass-through under it; staging copies
   Rome's DLLs; `config/launch.ini`'s working copy holds a player name and clan tag (never commit it); OPFOR's
   `research/notes` holds decompiler output and must never go public.

## Counts
Features (83): 21 equivalent, 26 partly there, 18 missing (must move), 7 not needed, 11 both / elsewhere. Patch-point
rows (56): 24 applied and equivalent, 10 applied but different, 20 not applied, 2 superseded; 122 of OPFOR's 225
addresses appear in battlefield-opfor.

## Missing
The start-queue hook; the registry / mutex / window / userdata redirects; the 12 menu patches; the Ad-Hoc list, the
digitless names and the mode-name redirect; the Onslaught menu picture and loading text; the MOD-IN-1 pad read; the
`[pad_aim]` curves and slider hooks; `[dev] virtual_pad`; the HUD key names; the pad bindings writer; the 51
diagnostic probes; `[unlocks] all_progression`; the PERS-SCORE-2 kills fix; the air-raid content (branch only); the
community-mod import; the map-editor export install; ini BOM stripping; CREDITS.

## Rulings check
No EA content in repos: yes. Vietnam opt-in: **no**. WW2 licence ruling: **no**. Tutorial excluded: partly. Weapon
balance: inherited only. Air raid: the DLL side matches, content not merged. LGPL XMA: yes. Pacific awards: not
built. WW2 opt-out: partly. Credits: **no** (added in bfo-fix3). The user said not to fix the ruling breaches until asked.

## Ranked move list
| Rank | Item | Size | Later status (2026-11-28) |
|---|---|---|---|
| 1 | network guard by resolved address, ordinals included | S | **fixed** in bfo-fix3 (5c978fd): every import whose target is a guarded function is routed, ordinals included; `[patches] offline_network_guard` |
| 2 | licence logic as OPFOR's; gate the sign-in patch on the opt-in; drop the redeem-popup patch | S-M | **deferred** to the end of the project (the licensing ruling); the start-queue hook carries a `TODO(licensing)` |
| 3 | the user-data redirect | S | **fixed** in bfo-fix3 (7de94c9): `SHGetSpecialFolderPathA` hooked, per-era folders under `<Documents>\Battlefield OPFOR\`, registry to HKCU, `-OPFOR` object names, first-use copy, `[paths] userdata` |
| 4 | CREDITS / LICENSE | XS | **fixed** in bfo-fix3 (29f5bcf): CREDITS.md and the MIT LICENSE |
| 5 | the start-queue hook | S | **fixed** in bfo-fix3 (18058ba), without the licence decision (deferred); the `[dev]` trigger is back |
| 6 | the missing guards; ungate the VO / SRV guards for the BFBC2 era | S | **fixed** in bfo-fix3 (70e84e2): the 0x577390 / 0x4EB4B0 / 0x5DEB30 guards, three probes, exit logs; the VO and texture-binding guards in every era |
| 7 | stop copying OPFOR's content (Onslaught pipeline, the mod import, NavKit outputs) | L | open (the WW2 and Onslaught pipelines move into xenolith under the three-repo plan) |
| 8 | the WW2 pipeline into xenolith | XL | open (three-repo plan, after the OR rounds) |
| 9 | the BFBC2 menu patches plus the Ad-Hoc / catalogue hooks | M | **pending** on branch `sp2` (SP-2, 2026-11-28): the 12 patches through `opfor-cli bfbc2-menus`, the hooks 0x95178F / 0x956C2F / 0x9421F0; the Onslaught menu picture and loading text not ported |
| 10 | input (MOD-IN-1, curves, menu pad, HUD keys, PS prompts, bindings, per-era aimers) | L | open (INP0-INP6) |
| 11 | persistence hardening | M | partly fixed in bfo-fix3 (d4b6e51): atomic `stats.txt`, `save_ini` keeps `[unlocks]` / `[redeemed]`, the game's clan-tag rule, ini BOM stripping |
| 12 | the map-editor export install | M | open |
| 13 | dev and research hooks; testrun / crash reader retargeted | M | partly: the `[dev]` trigger is back (18058ba); exit diagnostics in fix round 4 (**issued**) |
| 14 | retire the opfor-dll duplicates; Rome exclusion; ini keys | S | **issued**: HK1 removes `crates/opfor-dll`; Rome's DLLs no longer staged (d4b6e51) |
| 15 | port the C++ tests; condense the docs (KB0 did the docs); move research/notes to the private repo | M | docs **completed** (KB0, DOC1); `research/notes` moved to the private repository (DOC1, 2026-11-27); the C++ tests open |

## Live checks needed
DNS and Winsock blocked after fix 1; which Documents folder the BFBC2 era writes; that the Onslaught ports load in the
BFBC2 era without the gated guards.
