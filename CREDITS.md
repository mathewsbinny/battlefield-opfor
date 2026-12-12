# Credits

Battlefield OPFOR builds on the work of the Battlefield: Bad Company 2 modding community, and on its predecessor,
Project OPFOR BFBC2 (now retired and archived), whose credits it carries over.

- **Napisal** – BBC2 ModPack (v5): Onslaught and campaign-based multiplayer levels with AI, AI path data for
  multiplayer maps, and AI tuning for multiplayer-sized maps. His work was released for open use by the BFBC2
  community; the Onslaught module reuses and adapts his ideas and level work with credit. Napisal has seemingly
  passed away – this project remembers and thanks him.
- **Frankelstner** – documentation and scripts for the `.fbrb` archive and binary DBX formats.
- **Heico** – BFBC2 Toolkit (format reference).
- **OpenSAGE** – EA APT menu format knowledge (the basis of the APT reader and writer in `opfor-apt`).

3D models used by the WW2 (Battlefield 1943) content, each under CC-BY-4.0
(https://creativecommons.org/licenses/by/4.0/), converted for the game:
- "Type 38 Arisaka rifle" by Snijboer –
  https://sketchfab.com/3d-models/type-38-arisaka-rifle-40d06bd1d25b45e48fb9965c39901b13
- "Late WWII Arisaka Type 30" by swordmanck –
  https://sketchfab.com/3d-models/late-wwii-arisaka-type-30-d9ec4138a9a14c8fa9e35d0d89639094
- "Winchester Model 1897" by buh – https://sketchfab.com/3d-models/winchester-model-1897-6194ecd23344442fb23f5820f895a0d8

Font used by the WW2 content's menu art:
- "Permanent Marker" by Font Diner – Apache License 2.0, https://www.apache.org/licenses/LICENSE-2.0
  (https://fonts.google.com/specimen/Permanent+Marker)

The full credit lines, the licence texts and the files themselves are in [assets/ww2](assets/ww2/CREDITS.md).
Three more CC-BY models were downloaded during the port but no tool uses them ("M1903 A3 Springfield" by
Gintoki1234, "BAR M1918 Browning Automatic Rifle" by MaX3Dd, "Nambu Type 99 Machine Gun" by Alexander Kirby):
nothing of theirs is in this repository or in any build.

## Licences

battlefield-opfor's own code is MIT-licensed (`LICENSE`, and `license = "MIT"` in `Cargo.toml`).

It uses these crates of xenolith (its sibling engine and format library), all MIT: x360-containers, x360-frostbite
(built with `default-features = false`), x360-granny, x360-havok, x360-xenos-shader and x360-xenos-texture.
xenolith's **x360-xma** (the FFmpeg-derived XMA2 decoder) is LGPL-2.1-or-later and is **excluded**: x360-frostbite's
default features, which pull it in, are switched off, and no battlefield-opfor crate depends on it. Two separate
programs in the release zip do link it: `utility/xenolith.exe` (built from the pinned xenolith commit) and, when
included, the tool suite's `utility/bfbc2.exe` (MIT). The zip holds the LGPL-2.1 text
(`THIRD_PARTY_LICENSES/x360-xma-LGPL-2.1.txt`) and `THIRD-PARTY-NOTICES.txt`, which names for each program the
decoder's source URL and exact commit and how to relink it; both programs' complete sources are public at those
commits.

The models and the font above keep their own licences (CC-BY-4.0, Apache-2.0). This repository holds their
unmodified source files under `assets/ww2/`, with those licences in `assets/ww2/licences/`. The WW2 content built
from them embeds EA data and is staged on the user's machine, never distributed.

Battlefield: Bad Company 2, Battlefield 1943 and Battlefield: Bad Company are © Electronic Arts / DICE. Battlefield
OPFOR requires owned copies of the games; game content (including console-derived content inside third-party mods)
is taken from the user's own installations and is not distributed with Battlefield OPFOR.
