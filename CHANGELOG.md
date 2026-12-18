# Changelog

This file lists the changes a player can see in each release of Battlefield OPFOR. Releases are tagged `v<version>`
and published on the GitHub Releases page. No release has been tagged yet, so everything below is unreleased.

The format follows Keep a Changelog: each release has Added, Changed, Fixed and Removed sections, newest release first.

## Unreleased

### Added
- **The hub (`OPFOR.exe`):** one window to choose a game and start it. It offers Battlefield: Bad Company 2 (BFBC2),
  BFBC2 Vietnam, Battlefield: Bad Company (BFBC1) and Battlefield 1943 (BF1943), each with its own main menu.
- **Setup (`Setup.exe`):** installs the games from your own files. It copies what it needs from your PC BFBC2 install
  and never changes that install. It ports BFBC1 from your Xbox 360 disc image and BF1943 from your Xbox Live Arcade
  package, and can port the console Onslaught co-op levels. You can leave out Vietnam, BFBC1, BF1943 or Onslaught.
- **Repair and uninstall:** Setup can repair an install, and uninstall one game or everything it installed.
- **BFBC1:** its multiplayer maps and its campaign missions, with BFBC1's own menus, fonts, loading screens, campaign
  movies and English voice-over.
- **BF1943:** its four maps with BF1943's own menus, HUD, fonts and its game-specific systems (air raids, repair
  stations, landing gear).
- **Offline multiplayer with bots:** host a multiplayer match on your own PC and fill it with computer-controlled
  players. Setup builds the navigation data the bots need from your own game files. The bots join one by one once
  you are on a team, like players filling a server, and are all in before the round's start hold ends; a team
  without you keeps one slot free, so switching teams works without the "too many players" refusal.
- **Controllers:** Xbox and PlayStation pads, with button prompts that switch between keyboard, Xbox and
  PlayStation as you use them. A pad aims with each game's own console aim (turn speeds, stick curve and aim assist of
  BFBC2, Onslaught, BF1943 and BFBC1 on Xbox 360), read from your discs (BFBC2's from an optional BFBC2 Xbox 360
  disc image you can give Setup; without it BFBC2's pads use the PC aim); the mouse aims as in BFBC2 in BFBC2, BF1943,
  Onslaught and BFBC1.
- **Separate saves per game:** each game keeps its own settings, key bindings, career stats and campaign progress,
  under `Documents\Battlefield OPFOR` unless you choose another folder (`[paths] userdata` in `config\opfor.ini`).
  A multiplayer round's kills, deaths and score are added to your career once, when the round ends (or when you
  quit before it ends).
- **Offline by design:** the game engine talks to nothing beyond your own PC. Online sign-in screens are removed.
- **Licence notices in the release zip:** `THIRD-PARTY-NOTICES.txt` and the LGPL-2.1 text in `THIRD_PARTY_LICENSES\`
  cover the XMA2 audio decoder inside `utility\xenolith.exe` and, when the zip includes it, `utility\bfbc2.exe`: its
  licence, the exact source and commit, and how to rebuild either program with a changed decoder.

### Fixed
- **Onslaught levels grew with each Setup repair:** the Onslaught step translates the levels' shaders in place, and
  every rerun (a repair, or a new Onslaught source) added the translated shaders to the levels' shader databases
  again, leaving the earlier copies unused (`ons_mp_002`: about 2.5 MB more per run in its Dx9 database alone). A
  rerun now leaves the levels byte for byte as they were. An install that has already grown keeps its unused copies
  until Onslaught is installed fresh.
- **Memory growth when the game starts behind another window:** a game started while another program had the
  foreground grew by 1-2 MB a second until it crashed after about 15-20 minutes, in every game (DICE's BFBC2 does
  the same). Its memory now stays flat.
- **A game behind another window no longer keeps trying to go fullscreen:** a fullscreen game that started while
  another program had the foreground tried to switch to fullscreen 40-95 times a second, rebuilding its buffers each
  time, for as long as it stayed behind. It now waits until you switch to it and then goes fullscreen at once.
