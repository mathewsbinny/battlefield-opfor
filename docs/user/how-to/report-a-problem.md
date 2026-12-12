---
title: Report a problem
type: how-to
audience: player
status: current
owner: docs
last-reviewed: 2026-12-11
---
# Report a problem

Use this page when the game crashes, hangs or shows something wrong. A report with the right log files lets the
problem be found without guessing.

## Before you start
- Check [known issues](../reference/known-issues.md): the problem may already be known, with a workaround.
- Note what you did: the game, the map, the mode, and the last thing you pressed.

`<install>` is your Battlefield OPFOR folder.

## Steps
1. Close the game if it is still open. If it hangs, end `OPFOREngine.exe` in Task Manager.
2. Collect the log files from `<install>\user\logs\`:

   | File | What it holds |
   |---|---|
   | `opfor_host.log` | everything the engine host logged in the session |
   | `opfor_crash.log` | the crash lines only; it exists only after a crash |

3. If the problem is in Setup, copy the text from Setup's log area instead.
4. Save the install's state to a file. Open PowerShell in `<install>` and run:

   ```powershell
   .\utility\opfor-cli.exe install --status > status.txt
   ```

5. Open each file and remove anything you do not want to share, such as your player name or folder names.
6. Open a new issue on the Issues tab of the battlefield-opfor repository on GitHub
   (`https://github.com/<owner>/battlefield-opfor/issues`). Write:
   - what happened, and what you expected;
   - the game, map and mode, and whether it happens every time;
   - your graphics API (Dx9, Dx10 or Dx11) and your controller, if any.

   Attach the files from steps 2 to 4.

## If something goes wrong
| Symptom | Cause | Fix |
|---|---|---|
| `<install>\user\logs` is empty | the engine never started | describe the message the hub showed in its status line |

## See also
- [Choose a graphics API](choose-a-graphics-api.md)
- [Install folder](../reference/install-folder.md)
