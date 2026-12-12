---
title: How Battlefield OPFOR works
type: explanation
audience: player
status: current
owner: docs
last-reviewed: 2026-12-11
---
# How Battlefield OPFOR works

This page explains what Battlefield OPFOR does with your game files, why your BFBC2 install stays untouched, and why
the game never goes online. Read it if you want to know what happens on your PC before you install.

## The problem
Battlefield: Bad Company 2 (BFBC2) for PC needs online services that no longer run. The other games Battlefield OPFOR
offers (Vietnam aside) were only ever released on Xbox 360. Their files cannot run on a PC as they are, and they
cannot be shipped by anyone but their owner.

## How it works
```text
your BFBC2 PC install ----copy (read only)----> <install>\engine
your console game files --convert-------------> <install>\modules\<game>
                                                        |
OPFOR.exe (the hub) --> launch.ini --> OPFOREngine.exe (the engine host)
                                         runs BFBC2's engine from <install>\engine,
                                         serves the chosen game's files from <install>\modules,
                                         keeps all network traffic on this PC
```

1. **Setup copies, never changes.** Setup reads your BFBC2 install and copies the runtime it needs into your
   Battlefield OPFOR folder (`<install>`). It never writes to the BFBC2 folder, so BFBC2 keeps working as before.
2. **Your own files are converted on your PC.** The console games are converted from your own disc image or package
   by the tools in `<install>\utility`. Battlefield OPFOR ships no game content; the release holds only its own
   programs and files.
3. **The hub starts a match.** The hub (`OPFOR.exe`) writes the chosen game, map and your profile to
   `config\launch.ini`, then starts the engine host (`OPFOREngine.exe`).
4. **The engine host runs the game.** It loads BFBC2's own engine and points every file the engine asks for at the
   chosen game's files, so each game sees only its own menus, maps and sounds.
5. **Offline only.** The engine host lets the game talk to this PC only. Connections, name lookups and web requests
   to anything else fail before they leave the PC, and the game never listens on your network, so Windows Firewall
   does not ask about it. Offline multiplayer runs as a local server on your PC.
6. **Your data stays apart.** Each game keeps its settings in its own folder under
   `<documents>\Battlefield OPFOR` (`<documents>` is your Windows Documents folder), and its progress in `<install>\user`. The game also uses its own registry key
   and its own single-instance lock, so BFBC2 and Battlefield OPFOR can run side by side.

## Design choices
- **A copy instead of changes to BFBC2.** A copy costs disk space, but an uninstall or a broken conversion can never
  damage your BFBC2 install.
- **Every file the install writes is recorded.** That record (`<install>\ledger`) is what lets Setup repair a game or
  remove it cleanly.
- **Each game as it shipped.** The console games keep their own menus, controls and rules where the engine allows
  it, rather than being turned into BFBC2 look-alikes.

## Limits
- The console games depend on BFBC2's PC engine, so a game feature the PC engine lacks may be missing or work
  differently. Current problems are in [known issues](../reference/known-issues.md).
- There is no online play.

## See also
- [Install folder](../reference/install-folder.md)
- [Games and eras](../reference/games-and-eras.md)
