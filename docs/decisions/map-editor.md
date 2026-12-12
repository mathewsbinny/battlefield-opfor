# The map editor's rulings

The user's rulings that shaped the suite's map editor (`<suite>/bfbc2-map-editor`, `bfbc2-editor.exe`), as the
editor's architecture record wrote them down, oldest first. The design as built stays in the suite's record
(`<suite>/bfbc2-map-editor/EDITOR_ARCHITECTURE.md`); the goal is [../goals/map-editor.md](../goals/map-editor.md),
the plans not built yet [../plans/map-editor.md](../plans/map-editor.md). The one-line rows for these rulings are in
[README.md](README.md).

**Status:** written (KB2, 2026-11-28). A dated record: the rulings still hold unless a newer row in
[README.md](README.md) says otherwise. Where the editor was built differently, the suite's record says what was built.

> Origin: the suite's `bfbc2-map-editor/EDITOR_ARCHITECTURE.md`, sections 1 and 6, the decisions on G1 in 3.10, and the rulings that open 3.12 and rounds E3b, E3c and E3d, at suite main f7d5afd6 (2026-11-28). Moved into the knowledge base in round KB2 (2026-11-28); the suite keeps a one-line pointer where each part was, and its section numbers (code cites them). The text is unchanged; section numbers such as 3.8 or 3.12 are the suite document's, and paths are relative to `<suite>/`.

## 2026-11-16: the first rulings (the suite record's section 1)

- **Stage 1 edits existing maps.** Move, add and remove objects and gameplay entities on stock, Vietnam and WW2
  maps, then build, install and play them. This sets the baseline.
- **Stage 2 makes new maps.** New terrain, imported or randomized, populated with existing game assets.
- **Audience: public modders too.** A guided GUI with validation and plain-language errors, in line with the
  suite's beginner QUICKSTART and GUI plans. A power user can still drive every step from the command line.
- **Home: the Map Inspector gets an edit mode,** as the Navigation Studio did, on the shared core. It is not a
  separate tool. Under the performance ruling (3.8), the Map Inspector itself moves onto the Rust core and
  application, and the edit mode is part of it there.
- **Very fast, with parallelism:** a hybrid Rust core (3.8).
- **WW2 mode.** The editor makes Pacific War maps under an explicit WW2 content profile. WW2 kits, ww2_common and
  Package-only levels are used there, and modern kits are never placed on a WW2 map. This is the same rule as the
  planned WW2 mode of the AI tools.

## 2026-11-16: the open questions settled (the suite record's section 6)

1. **Stock maps are never overwritten.** An edited map whose base is one of the stock maps (BFBC2, Vietnam or
   WW2/Pacific War) is always installed under a new name, with its own registration and description. The editor
   refuses to install over a stock level. A **custom** map (one the editor made and installed) may be overwritten
   by a later build of its own project. The install records which levels are custom, so the overwrite check knows
   a custom level from a stock one.
2. **A project is data-driven and shareable without content.** Until a map is built and installed or exported, a
   project holds only data: the base level's name, the content profile, the operation log, generator settings and
   seeds, and references to game assets by name. It holds no EA content, no copied partitions, meshes or textures.
   It stays small (kilobytes) and rebuilds on another machine from that person's own game copy. Anything the editor
   needs from the game is derived again at build time, in a cache outside the project. The built or exported map is
   the only output that holds game content.
3. **The level installer lives in the suite,** shared by every tool: the editor, stockmp-ai, and the WW2 install,
   which would call it rather than keep its own copy.
4. **Every game mode, including Air Superiority and custom modes.** The editor authors maps for Conquest, Rush, Squad
   Rush, Squad Deathmatch, Onslaught and Pacific War's Air Superiority, and for **custom game modes**. A mode is data
   to the editor: a mode definition says which gameplay entities it needs and their rules (flags, stages, M-COMs,
   capture areas in the air, ticket rules, spawn rules), its GameModeData (ModeID, HUD layers, matchmaking id and
   bundles, as the retired OPFOR repository built AirSuperiority), and the validation that applies. Built-in modes and custom modes
   use the same definition format, so a modder can add a mode without changing the editor. One project can carry
   several mode layouts, as DICE's mode-specific levels do (MP_005GR, MP_005SR).

   Two lessons from Air Superiority (2026-11-14 to 16) carry over:
   - a custom mode that shares a matchmaking key with another mode must not break the menus (the blank browser
     rows, fixed in the retired OPFOR DLL);
   - its description's GameMode must resolve at load, or the level crashes (0x74EAB3).

## 2026-11-18: decisions on G1's first version (from 3.10)

What round G2 built from them is the suite record's 3.10, "Done in round G2".

- Team labels name the side's faction per level and content profile (US / RU, US / NVA, US / JP ...), not T1 / T2.
- The design tokens gain 3D-view variants of the team, neutral and status colours (readable on terrain in both
  themes) and a `scene-*` group (terrain, water, sky, object greys) where it helps.
- A third neutral colour for gameplay objects no team owns (objectives, combat areas), distinct from
  `team-neutral`, the selection orange, the accent and the status colours.
- Selection outlines show through walls; fly is right-button + WASD; F focuses.
- A Help menu in the top bar for new users: controls and shortcuts, a getting-started guide, what each workspace is
  for.
- Opening a level NavKit has not prepared prepares it from the editor (a Prepare step with progress, or done
  automatically on open), not by sending the user to another tool.
- **Live rendering is the goal for the 3D view:** terrain, water and objects drawn as the game draws them - its
  materials, textures, shaders (the shader translator, shaderview) and lighting - so a level looks in the editor as it
  does in game. The opaque water and plain terrain of G1 are a first step.

## 2026-11-18: the export's goal (from 3.12)

The user's goal: load Operation Aurora's map, edit it, save, export it, and find it in the level list on the next
launch. A campaign level is exported as a NEW multiplayer level; no original is ever written. Built in round E3:

## 2026-11-19: round E3b's answers (from 3.12, "Round E3b")

The user's answers to E3's open points: levels for BFBC1, BFBC2, Vietnam and WW2 by choice; each export with its own
in-game name and loading picture; the user chooses what a campaign base loses; placement stays E3's first guess,
editable, until E4's gameplay tools.

## 2026-11-19: round E3c, the announcer per profile (from 3.12, "Round E3c")

E3b's open defect: a WW2 export (Aurora, donor `guadal_canal`) failed one reference check. The grafted layer's
`guadal_canal_GameInfo` trigger set names `sound/vo/vo_common` lines that only the WW2 level's own copy of that bank
has. The user's ruling: the announcer follows the profile's own conventions (WW2 BF1943's voices as the retired OPFOR repository's WW2
levels have them, Vietnam the DLC's, BFBC2 its own, BFBC1 the BFBC1 maps' own). Copying back the hidden modern
partitions the base's own objects need stays as it is.


## 2026-11-19: round E3d, any map, any era, any mode (from 3.12, "Round E3d")

The user's goal: any map altered and exported for any multiplayer mode of the era the level is declared for
(BFBC1, BFBC2, Vietnam, WW2), then installed end to end - a stock BFBC2 map declared WW2, a WW2 Conquest level
declared a BFBC2 Rush level, Operation Aurora as a WW2 level with WW2 objects placed from WW2 bundles. The user's
rulings during the round: the era and the mode are **project settings**, and the mode layer is **editable project
data**, not a graft at export time; an era change gives the level the target era's kits, factions and teams; every
combination that cannot work fails in the check and the editor with a plain message; the proof is a list of named
**canary conversions**.

## Sources
- `<suite>/bfbc2-map-editor/EDITOR_ARCHITECTURE.md` at f7d5afd6 (the sections named above); the built design in its
  sections 3.1 - 3.12 and 9.
- [README.md](README.md) (the rulings log; the 2026-11-16 row).
