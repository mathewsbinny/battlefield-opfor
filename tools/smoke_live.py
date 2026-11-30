#!/usr/bin/env python3
"""Gate 2: Automated live front-end smoke harness for OPFOREngine.exe.

Launches OPFOREngine.exe for one or more eras (`bfbc1`, `bf1943`, `bfbc2`, `vietnam`),
tails `user/logs/opfor_host.log` and `user/logs/opfor_crash.log`, posts scripted Win32
keyboard input (`Enter`, `Down`, `Up`) to the game window to exercise `XBM7` + menu
transitions, checks hard runtime assertions (hooks, zero crashes, no BFBC1 UIMAIntro
splash loop), and closes the game cleanly.

Usage:
    python tools/smoke_live.py --era bfbc1 [--timeout 28]
    python tools/smoke_live.py --era bfbc1 --era bf1943
"""

from __future__ import annotations

import argparse
import ctypes
import ctypes.wintypes as wt
import re
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
EXE_PATH = REPO_ROOT / "OPFOREngine.exe"
LAUNCH_INI = REPO_ROOT / "config" / "launch.ini"
HOST_LOG = REPO_ROOT / "user" / "logs" / "opfor_host.log"
CRASH_LOG = REPO_ROOT / "user" / "logs" / "opfor_crash.log"

WM_CLOSE = 0x0010
WM_KEYDOWN = 0x0100
WM_KEYUP = 0x0101
VK_RETURN = 0x0D
VK_UP = 0x26
VK_DOWN = 0x28

user32 = ctypes.windll.user32
EnumWindowsProc = ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)


def find_window_for_pid(pid: int) -> int | None:
    found: list[int] = []

    def cb(hwnd: int, _lparam: int) -> bool:
        if not user32.IsWindowVisible(hwnd):
            return True
        wpid = wt.DWORD(0)
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(wpid))
        if wpid.value == pid:
            found.append(hwnd)
            return False
        return True

    user32.EnumWindows(EnumWindowsProc(cb), 0)
    return found[0] if found else None


def post_key(hwnd: int, vk: int) -> None:
    user32.PostMessageW(hwnd, WM_KEYDOWN, vk, 0)
    time.sleep(0.08)
    user32.PostMessageW(hwnd, WM_KEYUP, vk, 0)


def read_since(path: Path, offset: int) -> str:
    if not path.is_file():
        return ""
    with path.open("rb") as f:
        size = f.seek(0, 2)
        if size < offset:
            offset = 0
        f.seek(offset)
        return f.read().decode("utf-8", errors="replace")


def run_era_smoke(era: str, timeout: float) -> tuple[bool, list[str]]:
    print(f"\n=== [Gate 2 Smoke] era={era} (timeout={timeout:.0f}s) ===")
    if not EXE_PATH.is_file():
        return False, [f"missing {EXE_PATH}"]

    orig_ini = LAUNCH_INI.read_text(encoding="utf-8") if LAUNCH_INI.is_file() else None
    host_off = HOST_LOG.stat().st_size if HOST_LOG.is_file() else 0
    crash_off = CRASH_LOG.stat().st_size if CRASH_LOG.is_file() else 0

    proc: subprocess.Popen[bytes] | None = None
    failures: list[str] = []
    sent_enter = False
    sent_nav = False
    enter_time = 0.0
    hwnd: int | None = None

    try:
        LAUNCH_INI.parent.mkdir(parents=True, exist_ok=True)
        LAUNCH_INI.write_text(f"[launch]\nmode={era}\n", encoding="utf-8")

        proc = subprocess.Popen(
            [str(EXE_PATH)],
            cwd=str(REPO_ROOT),
        )
        t0 = time.monotonic()

        while time.monotonic() - t0 < timeout:
            elapsed = time.monotonic() - t0
            rc = proc.poll()
            if rc is not None:
                failures.append(f"process exited early after {elapsed:.1f}s with code {rc} (0x{rc & 0xFFFFFFFF:08X})")
                break

            log_chunk = read_since(HOST_LOG, host_off)
            if hwnd is None:
                m_hwnd = re.search(r"dx_overlay: subclassed game WndProc on hwnd=0x([0-9a-fA-F]+)", log_chunk)
                if m_hwnd:
                    hwnd = int(m_hwnd.group(1), 16)
                    print(f"  [{elapsed:4.1f}s] game window found (from dx_overlay): HWND=0x{hwnd:X}")
            crash_chunk = read_since(CRASH_LOG, crash_off)
            if crash_chunk.strip():
                failures.append(f"opfor_crash.log grew:\n{crash_chunk.strip()[:400]}")
                break

            # Once splash/title is active:
            # - BFBC1 sits on the "Press Start" splash (`enableAttraction`), so send Enter (A=0x12E)
            #   to trigger `startPressed` -> `userLogin`/`settingsLoaded` -> `UIMAIntro -> movieStop` -> main menu.
            # - BF1943 lands directly in the main menu (`legalDone` / `startBackgroundMovie`), so send
            #   D-pad Down + Up first to verify XBM7 navigation without triggering Quit.
            ready_trigger = (
                "enableAttraction" in log_chunk
                if era == "bfbc1"
                else ("startBackgroundMovie" in log_chunk or "legalDone" in log_chunk)
            )
            if hwnd and not sent_enter and (ready_trigger or elapsed >= 15.0):
                time.sleep(1.5)
                if era == "bfbc1":
                    print(f"  [{elapsed:4.1f}s] sending VK_RETURN (A=0x12E) to advance splash/menu")
                    post_key(hwnd, VK_RETURN)
                else:
                    print(f"  [{elapsed:4.1f}s] sending VK_DOWN + VK_UP (D-pad 0x0F/0x0E) in {era} main menu")
                    post_key(hwnd, VK_DOWN)
                    time.sleep(0.4)
                    post_key(hwnd, VK_UP)
                    sent_nav = True
                sent_enter = True
                enter_time = time.monotonic()

            # A few seconds after Enter on BFBC1, send D-pad Down + Up to exercise XBM7 menu navigation
            if hwnd and sent_enter and not sent_nav and (time.monotonic() - enter_time >= 5.0):
                print(f"  [{elapsed:4.1f}s] sending VK_DOWN + VK_UP (D-pad 0x0F/0x0E)")
                post_key(hwnd, VK_DOWN)
                time.sleep(0.4)
                post_key(hwnd, VK_UP)
                sent_nav = True

            # Early success exit if we've sent nav input and let it settle for 4s
            if sent_nav and (time.monotonic() - enter_time >= 9.0):
                break

            time.sleep(0.5)

        # Graceful shutdown
        if proc.poll() is None:
            if hwnd:
                user32.PostMessageW(hwnd, WM_CLOSE, 0, 0)
                try:
                    proc.wait(timeout=5.0)
                except subprocess.TimeoutExpired:
                    proc.terminate()
                    proc.wait(timeout=3.0)
            else:
                proc.terminate()
                proc.wait(timeout=3.0)

        # Final log inspection
        time.sleep(0.4)
        log_text = read_since(HOST_LOG, host_off)
        crash_text = read_since(CRASH_LOG, crash_off)

        if crash_text.strip():
            failures.append(f"opfor_crash.log recorded crash:\n{crash_text.strip()[:500]}")

        if "Tier 1 build-795745 hooks installed" not in log_text:
            failures.append("missing 'Tier 1 build-795745 hooks installed' line")
        if "core=10/10" not in log_text:
            failures.append("core hooks did not install 10/10")
        if "FATAL:" in log_text:
            failures.append("FATAL line present in opfor_host.log")

        if era in ("bfbc1", "bf1943"):
            if "hk3=3/3" not in log_text:
                failures.append("hk3 hooks did not install 3/3")
            if "xbm7(console_input):" not in log_text:
                failures.append("XBM7 host pad input never fired")
        if era == "bfbc1":
            if "hk4=4/4" not in log_text:
                failures.append("hk4 hooks did not install 4/4")
            if "cmd='startPressed'" not in log_text:
                failures.append("BFBC1 never left the splash screen (cmd='startPressed' never fired)")
            # Check for UIMAIntro splash loop: if UIMAIntro fired, ensure movieStop was sent
            # and we did not bounce right back into enableAttraction 1 / readyToLogin afterward.
            if "playUIMovie" in log_text and "UIMAIntro" in log_text:
                idx = log_text.rfind("UIMAIntro")
                after = log_text[idx:]
                if "movieStop" not in after and "handled" not in after:
                    failures.append("BFBC1 UIMAIntro was not intercepted with movieStop")
                if "readyToLogin" in after:
                    failures.append("BFBC1 bounced back to readyToLogin after UIMAIntro!")

        # Print milestone summary
        print("  --- Key log milestones ---")
        for line in log_text.splitlines():
            if any(
                k in line
                for k in (
                    "launch.ini mode=",
                    "hooks installed:",
                    "entering Frostbite",
                    "MainMenuDispatcher",
                    "console_menu(",
                    "startPressed",
                    "readyToLogin",
                    "playUIMovie",
                    "movieStop",
                    "querySavedGames",
                    "enableAttraction",
                    "xbm6:",
                    "xbm7(",
                    "profile(",
                    "FATAL:",
                )
            ):
                print(f"    {line}")

    finally:
        if proc is not None and proc.poll() is None:
            proc.kill()
        if orig_ini is not None:
            LAUNCH_INI.write_text(orig_ini, encoding="utf-8")

    ok = len(failures) == 0
    print(f"=== [Gate 2 Smoke] era={era}: {'PASS' if ok else 'FAIL'} ===")
    for f in failures:
        print(f"  FAIL: {f}")
    return ok, failures


def main() -> int:
    ap = argparse.ArgumentParser(description="OPFOR Gate 2 live front-end smoke harness")
    ap.add_argument("--era", action="append", required=True, choices=["bfbc1", "bf1943", "bfbc2", "vietnam"])
    ap.add_argument("--timeout", type=float, default=28.0)
    args = ap.parse_args()

    all_ok = True
    for era in args.era:
        ok, _ = run_era_smoke(era, args.timeout)
        if not ok:
            all_ok = False
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
