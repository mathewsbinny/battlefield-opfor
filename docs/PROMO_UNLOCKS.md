# Promotional Weapon Unlock Codes (Offline Reference)

Publicly released EA promotional unlock codes for Battlefield: Bad Company 2, supported offline by `opfor-host/src/persistence.rs` (saved permanently to `user/profile.ini` under `[redeemed]`):

| Kit | Weapon | Code |
|---|---|---|
| Assault | FN F2000 Assault Rifle | `v3teran` |
| Recon | QBU-88 Sniper Rifle | `your3mynextt4rget` |
| Support | M60 | `try4ndrunf0rcov3r` |
| Specialist | Silenced Uzi | `cov3r1ngthecorn3r` |
| Demolition | USAS-12 Shotgun | `aw3somef1rep0wer` |

Paid DLC / Veteran / SPECACT items remain out of scope for promo redemption.

## History (from project-opfor-bfbc2)
These codes were redeemed through EA's online service, which no longer operates. project-opfor-bfbc2 implemented the
offline *Redeem Code* in the main menu on 2026-10-14: it accepts exactly these publicly released codes and unlocks the
matching weapon permanently in the local profile (`profile.ini`, `[redeemed]`). No other codes are accepted.

Note (MV0, 2026-11-27): battlefield-opfor's `persistence.rs` currently sets all five promo bits whether or not a code
was redeemed; OPFOR's behaviour (only redeemed codes) is the target. See [issues/README.md](issues/README.md).

> Origin of the history section: project-opfor-bfbc2 `README_UNLOCKS.md`, last changed in commit 857487e
> (2026-10-19), taken from main f3a70ec; merged here in round KB0 (2026-11-27).
