---
title: Get started with Battlefield OPFOR
type: tutorial
audience: player
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Get started with Battlefield OPFOR

In this tutorial you install Battlefield OPFOR from the release zip, prepare it from your own copy of Battlefield: Bad
Company 2 (BFBC2), and start your first offline match. At the end you have a working install and the hub
(`OPFOR.exe`) open on its four game tiles.

## What you need
- Windows on a 64-bit PC, with at least 4 GB of memory. Setup warns below that.
- About 14 GB of free disk space for BFBC2 alone, and about 6 GB more for each console game you add.
- BFBC2 for PC, installed. If you also want Vietnam, the Vietnam expansion must be installed in it.
- Optional: your own console game files for the other games. See
  [supported game files](../reference/supported-game-files.md).

This page uses two placeholders:
- `<install>`: the folder you extract Battlefield OPFOR into, for example `C:\Games\Battlefield OPFOR`.
- `<bfbc2>`: the folder BFBC2 is installed in, the one that holds `BFBC2Game.exe`.

## 1. Extract the release
Download `battlefield-opfor-<version>-win64.zip` from the Releases page of the battlefield-opfor repository on
GitHub. Extract the whole zip into `<install>`.

You should see `Setup.exe`, `OPFOR.exe`, `OPFOREngine.exe` and the folders `config`, `utility` and `assets` in
`<install>`.

## 2. Run Setup
Double-click `<install>\Setup.exe`.

1. **OPFOR Folder:** check that it shows `<install>`.
2. **BFBC2 PC Folder (read-only):** Setup looks in the usual install folders. If the box is empty, click **Browse...**
   and pick `<bfbc2>`.
3. Leave the Vietnam box as it is (ticked) if your BFBC2 has the Vietnam expansion; untick it if not. Leave the
   console games unticked for now. You can add them later: see [add a game](../how-to/add-a-game.md).
4. Click **Preview Plan (Dry Run)**. Setup lists every step it will run and changes nothing.
5. Click **Install & Port**.

Setup shows each step as it runs. Preparing BFBC2 copies the files it needs from `<bfbc2>` into `<install>\engine`.
It never changes `<bfbc2>`.

## 3. Start the hub
With **Launch OPFOR.exe (Hub) automatically after Install** ticked (the default), the hub opens when Setup finishes.
Otherwise click **Launch Hub**, or double-click `<install>\OPFOR.exe`.

You should see four tiles: Battlefield 1943, BFBC2: Vietnam, Battlefield: Bad Company and Battlefield: Bad Company 2.
Only the games you installed have content.

## 4. Set your name
1. Open **Settings & Modules**.
2. Type your **Player Name** and, if you want one, a **Clan Tag** (letters and digits, at most 4).
3. Click **Save Profile**, then press `Esc` to go back to the hub.

## 5. Play a match
1. Select the Battlefield: Bad Company 2 tile with the arrow keys and press `Enter`, or click it.
2. Pick a map, then click **DEPLOY INTO ENGINE**.

The game starts in its own window. When you quit the match, you return to the hub.

## What you built
You now have a Battlefield OPFOR install that runs BFBC2 offline from its own copy of the game files. Your BFBC2
install is untouched, and your settings are kept apart from it.

## Next steps
- [Add a game](../how-to/add-a-game.md) from your console game files.
- [Use a controller](../how-to/use-a-controller.md).
- [How Battlefield OPFOR works](../explanation/how-bfo-works.md).
