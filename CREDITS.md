# Credits

Battlefield OPFOR builds on the work of the Battlefield: Bad Company 2 modding community, and on its predecessor
project-opfor-bfbc2 (Project OPFOR BFBC2), whose credits it carries over.

- **Napisal** – BBC2 ModPack (v5): Onslaught and campaign-based multiplayer levels with AI, AI path data for
  multiplayer maps, and AI tuning for multiplayer-sized maps. His work was released for open use by the BFBC2
  community; the Onslaught module reuses and adapts his ideas and level work with credit. Napisal has seemingly
  passed away – this project remembers and thanks him.
- **Frankelstner** – documentation and scripts for the `.fbrb` archive and binary DBX formats.
- **Heico** – BFBC2 Toolkit (format reference).
- **OpenSAGE** – EA APT menu format knowledge (the basis of the APT reader and writer in `opfor-apt`).

3D models used by the WW2 (Battlefield 1943) content, each under CC-BY-4.0
(https://creativecommons.org/licenses/by/4.0/), converted for the game:
- "Nambu Type 99 Machine Gun" by Alexander Kirby –
  https://sketchfab.com/3d-models/nambu-type-99-machine-gun-82365dfca7d7420bb05fde249c62d44b
- "M1903 A3 Springfield" by Gintoki1234 –
  https://sketchfab.com/3d-models/m1903-a3-springfield-fa6f760cd28b4d3db2011ab2cab0f719
- "Late WWII Arisaka Type 30" by swordmanck –
  https://sketchfab.com/3d-models/late-wwii-arisaka-type-30-d9ec4138a9a14c8fa9e35d0d89639094
- "BAR M1918 Browning Automatic Rifle" by MaX3Dd –
  https://sketchfab.com/3d-models/bar-m1918-browning-automatic-rifle-32af505a91f64bc69fc8fa224044fb6c
- "Type 38 Arisaka rifle" by Snijboer –
  https://sketchfab.com/3d-models/type-38-arisaka-rifle-40d06bd1d25b45e48fb9965c39901b13
- "Winchester Model 1897" by buh – https://sketchfab.com/3d-models/winchester-model-1897-6194ecd23344442fb23f5820f895a0d8

Font used by the WW2 content's menu art:
- "Permanent Marker" by Font Diner – Apache License 2.0, https://www.apache.org/licenses/LICENSE-2.0
  (https://fonts.google.com/specimen/Permanent+Marker)

## Licences

battlefield-opfor's own code is MIT-licensed (`LICENSE`, and `license = "MIT"` in `Cargo.toml`).

It uses these crates of xenolith (https://github.com/mathewsbinny/xenolith), all MIT: x360-containers, x360-frostbite
(built with `default-features = false`), x360-granny, x360-havok, x360-xenos-shader and x360-xenos-texture.
xenolith's **x360-xma** (the FFmpeg-derived XMA2 decoder) is LGPL-2.1-or-later and is **excluded**: x360-frostbite's
default features, which pull it in, are switched off, and no battlefield-opfor crate depends on it.

The models and the font above keep their own licences (CC-BY-4.0, Apache-2.0); this repository holds none of their
files. The WW2 content built from them is staged on the user's machine.

Battlefield: Bad Company 2, Battlefield 1943 and Battlefield: Bad Company are © Electronic Arts / DICE. Battlefield
OPFOR requires owned copies of the games; game content (including console-derived content inside third-party mods)
is taken from the user's own installations and is not distributed with Battlefield OPFOR.
