# Battlefield OPFOR

Battlefield OPFOR plays Battlefield: Bad Company 2 (BFBC2) and its family offline on a Windows PC. It runs five games
on BFBC2's own PC engine, from your own copies of them:

| Game | Made from |
|---|---|
| Battlefield: Bad Company 2 (campaign and multiplayer maps) | your BFBC2 PC install |
| BFBC2: Vietnam | the Vietnam expansion in your BFBC2 PC install |
| Battlefield: Bad Company (BFBC1) | your BFBC1 Xbox 360 disc image |
| Battlefield 1943 | your Battlefield 1943 Xbox Live Arcade package |
| Onslaught (co-operative) | your Xbox 360 Onslaught levels |

Matches run offline, on your PC. Battlefield OPFOR ships no game content: Setup builds the install from your files
and never changes your BFBC2 install.

## What you need
- Windows on a 64-bit PC, with at least 4 GB of memory.
- About 14 GB of free disk space for BFBC2, and about 6 GB more for each console game you add.
- BFBC2 for PC, installed (with the Vietnam expansion if you want Vietnam).
- Optional: your own console game files. See [supported game files](docs/user/reference/supported-game-files.md).

## Install
1. Download `battlefield-opfor-<version>-win64.zip` from this repository's Releases page.
2. Extract it into a folder of its own.
3. Run `Setup.exe`, point it at your BFBC2 folder, and click **Install & Port**.
4. Start `OPFOR.exe`, the hub, and pick a game.

[Get started](docs/user/tutorials/getting-started.md) walks through each step. To add a console game later, see
[add a game](docs/user/how-to/add-a-game.md).

## Documentation
- [The docs home](docs/README.md): every page, for players and for developers.
- [How Battlefield OPFOR works](docs/user/explanation/how-bfo-works.md): your files, your BFBC2 install left alone,
  offline play.
- [Games and eras](docs/user/reference/games-and-eras.md): the maps and modes of each game.
- [Known issues](docs/user/reference/known-issues.md) and [report a problem](docs/user/how-to/report-a-problem.md).
- [Repair or uninstall](docs/user/how-to/repair-or-uninstall.md).

## For developers
- [Build and test](docs/dev/tutorials/build-and-test.md): from a fresh clone to a passing build, test run and docs
  check.
- [Architecture](docs/dev/explanation/architecture.md): the hub, Setup, the engine host and the modules.
- [Repositories](docs/dev/explanation/repositories.md): the libraries Battlefield OPFOR is built on, among them
  xenolith, the Xbox 360 conversion kit (`https://github.com/<owner>/xenolith`).
- [Contributing](CONTRIBUTING.md): the checks a change must pass.

## Licence
Battlefield OPFOR is MIT-licensed ([LICENSE](LICENSE)). The XMA2 audio decoder (xenolith's `x360-xma`) is
LGPL-2.1-or-later and runs only inside separate programs: `utility\xenolith.exe`, and the tool suite's
`utility\bfbc2.exe` when a release includes it. The release zip's `THIRD-PARTY-NOTICES.txt` names the decoder's exact
source and commit for each. Third-party credits are in [CREDITS.md](CREDITS.md).
