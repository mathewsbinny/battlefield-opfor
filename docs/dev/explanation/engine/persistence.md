# Persistence: profiles, stats, unlocks, awards and saves

**Status:** **written**. The OPFOR offline path was tested in game before the pause (profile, unlocks, promo codes,
all-progression); stats recording waits for a full-round test; the award engine is not built. battlefield-opfor's
port of it still breaks two rulings (MV0); licensing is deferred to the end of the project by the user's ruling.
Checked 2026-11-28 (KB1).

## Current truth: the engine
- On join the server makes a stats object and asks EA's back end for its values. Offline nobody answers.
- **Unlocks** come from 11 kit-score buckets and the rank table; licence items are added afterwards. The unlock
  computation is at 0x8639D0, the licence step at 0x8527D0. Data: `Persistence/Weapons.dbx` and
  `Specializations.dbx`. Licence tokens: ka / ke / km / kr, nam, sa..sr, le, vet, gst. `Server.UnrestrictedUnlocks`
  is never set.
- **Ranks:** BFBC2 has 50 (6,500 to 5,400,000 points); the rank table entries are 0x3C bytes. BF1943 has 50 ranks
  from 50 to 160,000 points (a kill is 10 points); see the contradiction below.
- **Awards:** BFBC2 has 451 (stars, insignias, pins, achievements). The award listener's criterion objects are made by
  a factory and keyed by criteria type, which also decides when progress resets. Per-level `MP_Awards`.
- **Scoring:** normally needs 4 or more clients (the scoring flag stays clear below that). Bots are named players who
  never score. OPFOR's patch lets a human's kill of a bot score, but the career save drops it because the stats
  pointer is set only by EA's answer.
- **Settings:** user data lives under `<Documents>\BFBC2\`. `settings.ini` (4 sections, 29 keys) picks the window and
  the D3D version at start-up; `GameSettings.ini` (nine categories) has its defaults in the startup bundle;
  `GameSettings.bin` holds the rest. A value that does not parse becomes 0. Key bindings are XML user files.

## Current truth: OPFOR's offline path (project-opfor-bfbc2)
- The player name and clan tag come from `profile.ini` (the game's own tag rule, 0x743A70); the offline identity
  method that otherwise names the player "Human player" is hooked.
- The stats listener's vtable slot is swapped, so each commit is written to `stats.txt`, and that feeds the game's own
  unlock computation.
- A post-hook on the licence step only ever adds bits: promo codes (saved under `[redeemed]`), `nam` behind the
  Vietnam opt-in, and every licence item on WW2 levels only. Premium items (SPECACT, Veteran, Limited Edition, kit
  packs) stay locked. `[unlocks] all_progression=1` grants all rank and kit rewards.
- Settings and bindings go to `<Documents>\Project OPFOR\BFBC2\`; the registry key and the mutex get OPFOR's own
  names. Onslaught best times have their own file.

## battlefield-opfor today (main, 2026-11-28)
- **User data (bfo-fix3, 7de94c9):** a port of OPFOR's redirect (`crates/opfor-host/src/userdata.rs`). The game's real
  lookup, `SHGetSpecialFolderPathA(CSIDL_PERSONAL)`, is hooked, and `SHGetFolderPathW` gives the same answer. Each era
  has its own folder under `[paths] userdata` (default `<Documents>\Battlefield OPFOR\`): `BFBC2` (with Vietnam),
  `BFBC1`, `BF1943`; none shares project-opfor-bfbc2's `Project OPFOR` folder. On first use the base game's
  `settings.ini`, `GameSettings.ini` / `.bin` and key bindings are copied in once. The registry key goes to
  `HKCU\Software\Battlefield OPFOR\BFBC2`, and `BFBC2*` mutex, event and semaphore names get an `-OPFOR` suffix.
  Before this (MV0, 2026-11-27) only `SHGetFolderPathA` / `W` were hooked and the registry and mutex were shared.
- **Clan tags** follow the game's own rule (0x743A70: ASCII letters and digits, at most 4; d4b6e51).
- **Ruling breach (unchanged):** it grants every licensed item in every era and sets all five promo bits whether or
  not anything was redeemed. Fix: OPFOR's logic (MV0 rank 2). Not fixed: licensing is deferred to the end of the
  project (bfo-fix3 left `TODO(licensing)` in `start_queue.rs`).
- `stats.txt` is one file for every era; since bfo-fix3 (d4b6e51, merged 2026-11-27) it is written atomically.
- BFBC1's saved-games list is probably empty: a profile hook bypasses the engine case that fills it (XB3D0 C).

## Promotional unlock codes
EA released five public promotional codes, one weapon per kit, redeemed through its online service, which no longer
runs. project-opfor-bfbc2 added an offline *Redeem Code* to the main menu (2026-10-14): it accepts exactly these
codes and unlocks the weapon permanently in `profile.ini` under `[redeemed]`; no other code is accepted, and paid
DLC, Veteran and SPECACT items are never redeemable.

| Kit | Weapon | Code |
|---|---|---|
| Assault | FN F2000 | `v3teran` |
| Recon | QBU-88 | `your3mynextt4rget` |
| Support | M60 | `try4ndrunf0rcov3r` |
| Specialist | Silenced Uzi | `cov3r1ngthecorn3r` |
| Demolition | USAS-12 | `aw3somef1rep0wer` |

battlefield-opfor (checked 2026-11-28, `crates/opfor-host/src/persistence.rs`): the same five codes and the menu's
`redeemCode` command are handled, and `[redeemed]` survives a save (bfo-fix3, d4b6e51), but the licence hook grants
every promo bit, SPECACT, Veteran and Limited Edition item in every era by default, so a redeemed code changes
nothing. That is the ruling breach above; OPFOR's behaviour (only redeemed codes) is the target.

## Pacific War careers (ruled 2026-11-15)
A separate career file, BF1943's ranks and point scale, BF1943's 12 hidden Xbox achievements as trophies, our own
stars system, and awards that need missing content shown and earnable once it lands. The BF1943 award, rank and
dog-tag tables are mapped in the spec. The award engine is not built.

## Settled: BF1943's rank count
50 ranks (PERS-WW2-2, verified; the awards ruling; EP0, 2026-11-27: 60 RankLevelData entries, 50 referenced). XBM0
and an earlier coordinator note said 25; BFBC1 has 25 named ranks, and BF1943's r001-r025 textures look like an
earlier 25-rank version, the likely sources of the mix-up. Row S1 of
[../issues/contradictions.md](../../../issues/contradictions.md).

## Sources
- `<suite>/spec/engine/persistence.md` (PERS-*, 25 rules; PERS-SCORE-2, PERS-WW2-2, PERS-AWD-4 / 5),
  `<suite>/spec/engine/settings.md` (SET-*), `<suite>/spec/engine/bot_ai.md` (scoring gates).
- `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 4,
  [WW2_AWARDS_COMPARISON_2026-11-15.md](../../../research/opfor/WW2_AWARDS_COMPARISON_2026-11-15.md).
- The promotional codes: project-opfor-bfbc2 `README_UNLOCKS.md` (commit 857487e, 2026-10-19), merged into
  `docs/PROMO_UNLOCKS.md` in KB0 and folded here in KB1 (2026-11-28).
- [MV0 report](../../../research/rounds/MV0_REPORT_2026-11-27.md) headline 3, [XB3D0 report](../../../research/rounds/XB3D0_REPORT_2026-11-27.md) section C, [MC0 report](../../../research/rounds/MC0_REPORT_2026-11-27.md) finding 9.
