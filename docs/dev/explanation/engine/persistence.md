---
title: Persistence
type: explanation
audience: developer
status: current
owner: host
last-reviewed: 2026-12-11
---
# Persistence

This page explains how the BFBC2 engine keeps profiles, stats, unlocks, awards and saves, and how bfo's host keeps
them offline and apart per game. Read it before you change `persistence.rs`, `userdata.rs` or anything that writes
under `user/`.

## The problem
The engine stores career stats on EA's back end, which no longer answers, so offline nobody records a kill or an
unlock. Its settings and saves live in one Documents folder that the base game also uses. bfo runs several games on
one engine, and each needs its own career, settings and saves without touching the player's base BFBC2 data.

## How it works

### The engine
- On join the server makes a stats object and asks EA's back end for its values. Offline nobody answers
  (`<suite>/spec/engine/persistence.md`, PERS-*).
- **Unlocks** come from 11 kit-score buckets and the rank table; licence items are added afterwards. The unlock
  computation is at 0x8639D0 and the licence step at 0x8527D0. The data is `Persistence/Weapons.dbx` and
  `Specializations.dbx`. Licence tokens: ka / ke / km / kr, nam, sa to sr, le, vet, gst.
- **Ranks:** BFBC2 has 50 (6,500 to 5,400,000 points; rank table entries are 0x3C bytes). BF1943 has 50 ranks from
  50 to 160,000 points, a kill being 10 points (PERS-WW2-2).
- **Awards:** BFBC2 has 451 (stars, insignias, pins, achievements). The award listener's criterion objects are made
  by a factory keyed by criteria type, which also decides when progress resets.
- **Scoring** normally needs 4 or more clients. Bots are named players who never score.
- **Settings** live under `<Documents>\BFBC2\`: `settings.ini` (4 sections, 29 keys) picks the window and the
  Direct3D version at start-up; `GameSettings.ini` (nine categories) has its defaults in the startup bundle;
  `GameSettings.bin` holds the rest. A value that does not parse becomes 0. Key bindings are XML user files
  (`<suite>/spec/engine/settings.md`, SET-*).

### The stats hand-overs
The server's stats manager hands each changed stats object to the listener's slot +0x20 with a second argument
(PERS-SAVE-2):
- **0, the checkpoint** (0x84CAE0, every 300 s of a round; switch `Server.DisableCheckpoints`);
- **1, the finalize** (0x84CB90; switch `Server.DisableFinalize`), run at a round's end (0x86FAD0) and at every
  campaign save (0x687EC0, CAMP-SAVE-4).

The host's detour (`crates/opfor-host/src/persistence.rs`) writes only on the local player's finalize:
- in a multiplayer session it writes the career (`stats.txt`) and ends the Onslaught round clock;
- in a campaign session it writes `stats_campaign.txt`, beside `stats.txt`, in the same `name=value` format;
- a checkpoint writes nothing.

The session comes from the UI manager's single-player byte (+0x82CC0, set by the start queue 0x951E00 for start
types 3 and 4, cleared for 0, 1 and 9), else from the last start type the start queue saw. The unlock computation
(hooked at 0x8639D0) seeds the local player from the same session's file, so local stats feed the game's own unlock
engine. Files are written atomically.

### Kills reach the career
The round's scoring adds `kills`, `deaths`, `teamkills` and the `sc_*` score through the player's scoring record,
and only when the record points at a stats object (+0x24, PERS-SCORE-2). Only EA's answer sets that pointer (the
attach 0x866240, called from the stats-arrived handler at 0x86BF30), so offline the scoring added nothing and the
career kept no kills. After seeding the local player's stats, the host makes the same attach call on the server's
scoring object, with the flag set as in a full answer. The game's own rules then decide what counts: a human's
kill of a bot scores, a bot's kills and a bot's death do not (bots have no record), and a human killed by a bot gets
the death, which the scoring adds at 0x86C0B5 before its AI-killer test at 0x86C12D (PERS-SCORE-1; read statically,
a live round confirms it).

The attach does two more things a full answer would (review of MERGE-T8):
- it writes the player's own `veteran` value (player + 0xDC8, read by 0x532230) into the stats' `veteran` when they
  differ (0x8662BE - 0x86632E). EA's answer fills that player field online; offline it stays 0, so the host puts the
  career's `veteran` back into the stats right after the attach;
- it reads the stats' `score` and sends it to the player's client in a network message (0x842AD0, 0x64ECD0,
  0xC0A390): the career score the client shows. The round's score is not touched.

The attach registers a stats listener each time it runs (0x863950), so the host attaches once per scoring record and
stats object: a later join of the local player with the same pair skips both the attach and the re-seed from the
file, which would overwrite the kills the round has already counted.

### Where each game's data goes
| Data | BFBC2 and Vietnam | BFBC1 | BF1943 | BF1943+ |
|---|---|---|---|---|
| career and campaign stats | `user/` | `user/bfbc1/` | `user/bf1943/` | `user/bf1943plus/` |
| settings, key bindings, campaign save | `<userdata>\BFBC2\BFBC2\` | `<userdata>\BFBC1\BFBC2\` | `<userdata>\BF1943\BFBC2\` | as BF1943 |

`<userdata>` is `[paths] userdata` in `config/opfor.ini`; empty means `<Documents>\Battlefield OPFOR`. The redirect
is in `crates/opfor-host/src/userdata.rs`:
- the game's Documents lookup (`SHGetSpecialFolderPathA(CSIDL_PERSONAL)`, plus `SHGetFolderPathW`) returns the
  active era's folder, to which the game appends its own `\BFBC2`;
- on an era folder's first use the base game's `settings.ini`, `GameSettings.ini`, `GameSettings.bin` and key
  bindings are copied in once, so a base-game campaign continues;
- the registry key `HKLM\SOFTWARE\DICE\ROME\Game` goes to `HKCU\Software\Battlefield OPFOR\BFBC2`;
- `BFBC2*` mutex, event and semaphore names get an `-OPFOR` suffix, so the base game and bfo can run side by side;
- `[paths] userdata = shared` keeps the base game's folders, key and names (for tracing only).

The campaign save is `GameSettings.bin` (its `header` and `body` streams, CAMP-SAVE-1) in the era's folder.

### Profile and clan tag
The player name and clan tag live in `user/profile.ini` `[profile]` (`crates/opfor-host/src/profile.rs`). The menu's
Player Profile dialog saves them; the host injects them into the join (`Client::sendJoin`, 0x55DFB0) and replaces the
offline identity slot (0x01433B3C), so the scoreboard shows the profile name instead of "Human player". Clan tags
follow the game's own rule (0x743A70: ASCII letters and digits, at most 4).

### Promotional unlock codes
EA released five public promotional codes, one weapon per kit, redeemed through its online service, which no longer
runs. The host handles the menu's `redeemCode` command offline (`handle_menu_command` in `persistence.rs`). It
accepts exactly these codes and answers the dialog; any other code is rejected:

| Kit | Weapon | Code |
|---|---|---|
| Assault | FN F2000 | `v3teran` |
| Recon | QBU-88 | `your3mynextt4rget` |
| Support | M60 | `try4ndrunf0rcov3r` |
| Specialist | Silenced Uzi | `cov3r1ngthecorn3r` |
| Demolition | USAS-12 | `aw3somef1rep0wer` |

### Licence items today
The host's post-hook on the licence step (0x8527D0) runs after DICE's code:
- with `[unlocks] all_progression = true` (the default) it grants every licence item;
- with `false` it grants only the items a game needs (Vietnam's `nam`, BF1943's licensed weapons), and progression
  comes from the era's own stats;
- it sets all five promotional bits in every case, so a redeemed code changes nothing; the host does not store
  redeemed codes.

The target behaviour is the user's licence ruling: only redeemed codes, `nam` behind the Vietnam opt-in, and paid
DLC, Veteran and SPECACT items never granted. That work is deferred to the end of the project, by the user's ruling
(`REL-02`). It is a grant only; no ownership check is bypassed.

## Design choices
- **Local files, the game's own unlock engine.** Feeding local stats into DICE's unlock computation keeps unlocks
  exactly as DICE ranks them, instead of a second unlock system.
- **A folder per game.** Separate folders keep each game's settings, bindings and saves apart, and leave the base
  game's own data untouched.
- **Write on finalize only.** Checkpoints would rewrite the career every 300 s and end the Onslaught clock early.

## Limits
- The award engine for BF1943 and BFBC1 is not built; their award tables are mapped in the spec.
- BFBC1's saved-games list is probably empty, because a profile hook bypasses the engine case that fills it.
  **Static only.**
- Licence grants do not yet follow the ruling (`REL-02`).

## See also
- Spec: `<suite>/spec/engine/persistence.md`, `<suite>/spec/engine/settings.md`, `<suite>/spec/engine/campaign.md`
  (CAMP-SAVE-*), `<suite>/spec/engine/bot_ai.md` (scoring gates).
- Code: `crates/opfor-host/src/persistence.rs`, `crates/opfor-host/src/userdata.rs`,
  `crates/opfor-host/src/profile.rs`.
- [Offline network](offline-network.md), [DICE AI and path data](dice-ai.md) (scoring with bots).
