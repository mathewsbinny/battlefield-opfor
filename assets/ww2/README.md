# assets/ww2: the Pacific War's own source files

The third-party and own files the WW2 (Battlefield 1943 / Pacific War) builders read, other than the user's game
data. Round WW2B1 (2026-11-28) put them here from the design of round WW2B0
([its report](../../docs/research/rounds/WW2B0_REPORT_2026-11-28.md)). Before this, the only copies were on the
development PC.

## What is here
| Path | What | Licence |
|---|---|---|
| `models/type38/type_38_arisaka_rifle.glb.part01..07` | the Type 38 Arisaka rifle (glTF binary, 6,825,056 B) | CC-BY-4.0 |
| `models/type30/late_wwii_arisaka_type_30.glb` | the Type 30 bayonet (94,788 B) | CC-BY-4.0 |
| `models/m1897/winchester_model_1897.glb.part01..09` | the Winchester Model 1897 (8,909,608 B) | CC-BY-4.0 |
| `fonts/PermanentMarker-Regular.ttf` | the Permanent Marker font (74,632 B) | Apache-2.0 |
| `images/lcvp/landing_lcvp_pd.png.part01..03` | the LCVP landing photo, the Pacific War menu background (PNG, 1600 x 1248, 2,962,341 B) | public domain (US government work) |
| `licences/` | the CC-BY-4.0 legal code, the font's Apache-2.0 licence, each model's `license.txt` as downloaded, the photo's public-domain notice | |
| `manifest.toml` | per asset: size, sha256, licence, author, source URL, the builders that read it; per part and licence file: size and sha256 | |
| `approvals.toml` | the user's sign-offs that builders gate on (the weapon icons, 2026-11-06) | |
| [CREDITS.md](CREDITS.md) | the attributions | |

## What is not here
- **No EA content.** Every built WW2 asset embeds EA data (DICE mesh containers, skeletons, animations, detail
  textures), so built output never ships; only these sources and the recipes do.

## Split files
No tracked file may reach 1,000,000 bytes (a test in `crates/opfor-cli/src/ww2_assets.rs` checks every tracked
file). A larger source is cut, byte-exact, into parts of at most 999,999 bytes named `<file>.partNN`. Joining
the parts in order gives the original file, whose sha256 is in `manifest.toml`, so the builders read exactly the
file the rebuild oracle was recorded from.

`opfor-cli ww2-assets [--out <dir>]` checks every part, licence file and whole file against the manifest, and with
`--out` writes the reassembled files there. Setup will run it before the WW2 build (round WW2B5). Git keeps every
file here byte for byte (`.gitattributes`: `-text`).

## Inputs that stay on the user's machine
BF1943 (the user's Xbox 360 package) and BFBC2 with the **Vietnam DLC**: the WW2 kits are built on Vietnam's kit
data, so Setup requires it for the Pacific War ([decision](../../docs/decisions/README.md)).
