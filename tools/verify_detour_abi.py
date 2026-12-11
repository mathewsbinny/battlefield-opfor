#!/usr/bin/env python3
"""Gate 1: Verify x86 calling convention & `ret N` stack cleanup for every opfor-host detour.

Parses every `install_detour(ADDR, &PROLOGUE, detour_fn ...)` in `crates/opfor-host/src/` and `crates/opfor-bots/src/`,
resolves `ADDR` and `detour_fn`'s Rust ABI + parameter list, disassembles the target function
in `engine/frostbite.bin` via basic-block CFG traversal, and asserts that:
  1. The function's prologue bytes in `frostbite.bin` match the Rust constant (when resolved).
  2. Every reachable `ret` / `ret N` epilogue in `frostbite.bin` cleans the exact number of
     stack bytes expected by the Rust detour's `extern "<abi>"` signature.

Exit code 0 = all detours verified; non-zero = ABI or prologue mismatch found.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import struct
import sys
from collections import deque
from pathlib import Path

try:
    import capstone
except ImportError:
    print("ERROR: capstone is required (`pip install capstone`)", file=sys.stderr)
    sys.exit(2)

REPO_ROOT = Path(__file__).resolve().parent.parent
SRC_ROOT = REPO_ROOT / "crates" / "opfor-host" / "src"
# the bot code's detours are in opfor_bots.dll (round HOST-11)
BOTS_SRC_ROOT = REPO_ROOT / "crates" / "opfor-bots" / "src"
# the game tier (README, "Game-data tests"): BFO_ROOT names the install whose engine is checked
FROSTBITE_BIN = Path(os.environ.get("BFO_ROOT") or REPO_ROOT) / "engine" / "frostbite.bin"

# Known tail-call-only or mid-function detours whose CFG exits via jmp to another function
# (mapped to their verified stack cleanup bytes, verified manually against frostbite.bin).
KNOWN_TAIL_CLEANUP: dict[int, int] = {}


class PeImage:
    def __init__(self, path: Path) -> None:
        self.data = path.read_bytes()
        e_lfanew = struct.unpack_from("<I", self.data, 0x3C)[0]
        num_sec = struct.unpack_from("<H", self.data, e_lfanew + 6)[0]
        opt_sz = struct.unpack_from("<H", self.data, e_lfanew + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, e_lfanew + 24 + 28)[0]
        sec_off = e_lfanew + 24 + opt_sz
        self.sections: list[tuple[str, int, int, int]] = []
        for i in range(num_sec):
            o = sec_off + i * 40
            name = self.data[o : o + 8].rstrip(b"\x00").decode("ascii", errors="replace")
            vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", self.data, o + 8)
            self.sections.append((name, self.image_base + vaddr, rptr, rsize))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.detail = False

    def va_to_off(self, va: int) -> int | None:
        for _, vstart, rptr, rsize in self.sections:
            if vstart <= va < vstart + rsize:
                return rptr + (va - vstart)
        return None

    def read(self, va: int, n: int) -> bytes | None:
        off = self.va_to_off(va)
        if off is None or off + n > len(self.data):
            return None
        return self.data[off : off + n]

    def find_ret_bytes(self, start_va: int, max_insns: int = 1200, max_span: int = 0x4000) -> set[int]:
        """Follow intra-function basic blocks from `start_va` and collect all `ret N` immediates."""
        rets: set[int] = set()
        visited: set[int] = set()
        queue: deque[int] = deque([start_va])
        insns_seen = 0

        while queue and insns_seen < max_insns:
            bb_va = queue.popleft()
            if bb_va in visited:
                continue
            if not (start_va - 0x400 <= bb_va <= start_va + max_span):
                continue
            off = self.va_to_off(bb_va)
            if off is None:
                continue
            cur = bb_va
            while insns_seen < max_insns:
                if cur in visited:
                    break
                visited.add(cur)
                insns_seen += 1
                chunk = self.data[self.va_to_off(cur) : self.va_to_off(cur) + 16]
                decoded = list(self.md.disasm(chunk, cur, count=1))
                if not decoded:
                    break
                ins = decoded[0]
                mn = ins.mnemonic
                op = ins.op_str.strip()

                if mn == "ret":
                    if op == "":
                        rets.add(0)
                    else:
                        try:
                            rets.add(int(op, 0))
                        except ValueError:
                            pass
                    break
                if mn in ("int3", "ud2"):
                    break
                if mn == "jmp":
                    # Follow direct intra-function jumps; skip indirect jump tables / tail calls far away
                    try:
                        tgt = int(op, 0)
                        if start_va <= tgt <= start_va + max_span:
                            queue.append(tgt)
                    except ValueError:
                        pass
                    break
                if mn.startswith("j"):
                    try:
                        tgt = int(op, 0)
                        if start_va <= tgt <= start_va + max_span:
                            queue.append(tgt)
                    except ValueError:
                        pass
                cur = ins.address + ins.size
        return rets


def strip_comments(src: str) -> str:
    src = re.sub(r"/\*.*?\*/", "", src, flags=re.S)
    src = re.sub(r"//[^\n]*", "", src)
    return src


def collect_constants(files: list[Path]) -> tuple[dict[str, int], dict[str, bytes]]:
    addrs: dict[str, int] = {}
    prologues: dict[str, bytes] = {}
    const_usize_re = re.compile(
        r"\b(?:pub(?:\([^)]*\))?\s+)?const\s+([A-Z0-9_]+)\s*:\s*usize\s*=\s*(0x[0-9A-Fa-f_]+)\s*;"
    )
    const_bytes_re = re.compile(
        r"\b(?:pub(?:\([^)]*\))?\s+)?const\s+([A-Z0-9_]+)\s*:\s*\[\s*u8\s*;\s*\d+\s*\]\s*=\s*\[([^\]]+)\]\s*;"
    )
    for f in files:
        text = strip_comments(f.read_text(encoding="utf-8"))
        for m in const_usize_re.finditer(text):
            val = int(m.group(2).replace("_", ""), 16)
            addrs[m.group(1)] = val
            addrs[f"{f.stem}::{m.group(1)}"] = val
        for m in const_bytes_re.finditer(text):
            vals = [int(x.strip().replace("_", ""), 0) for x in m.group(2).split(",") if x.strip()]
            prologues[m.group(1)] = bytes(vals)
            prologues[f"{f.stem}::{m.group(1)}"] = bytes(vals)
    return addrs, prologues


def param_stack_size(ty: str) -> int:
    t = ty.strip()
    if t in ("f64", "u64", "i64"):
        return 8
    return 4


def is_fastcall_reg_eligible(ty: str) -> bool:
    t = ty.strip()
    return t not in ("f32", "f64", "u64", "i64")


def rust_expected_ret_bytes(abi: str, params_raw: str) -> int:
    params_raw = params_raw.strip()
    if not params_raw:
        return 0
    # Split top-level comma-separated parameters
    params: list[str] = []
    depth = 0
    cur: list[str] = []
    for ch in params_raw:
        if ch in "(<[{":
            depth += 1
        elif ch in ")>]}":
            depth -= 1
        if ch == "," and depth == 0:
            s = "".join(cur).strip()
            if s:
                params.append(s)
            cur = []
        else:
            cur.append(ch)
    s = "".join(cur).strip()
    if s:
        params.append(s)

    types = [p.split(":", 1)[1].strip() for p in params if ":" in p]
    if abi in ("cdecl", "C"):
        return 0
    if abi == "fastcall":
        regs_left = 2
        stack = 0
        for t in types:
            if regs_left > 0 and is_fastcall_reg_eligible(t):
                regs_left -= 1
            else:
                stack += param_stack_size(t)
        return stack
    if abi == "thiscall":
        regs_left = 1
        stack = 0
        for t in types:
            if regs_left > 0 and is_fastcall_reg_eligible(t):
                regs_left -= 1
            else:
                stack += param_stack_size(t)
        return stack
    if abi in ("stdcall", "system"):
        return sum(param_stack_size(t) for t in types)
    raise ValueError(f"Unsupported ABI: {abi}")


def find_detour_fn(src: str, fn_name: str) -> tuple[str, str, bool] | None:
    pat = re.compile(
        rf'(#\[[^\]]*naked[^\]]*\]\s*)?(?:pub(?:\([^)]*\))?\s+)?unsafe\s+extern\s+"([^"]+)"\s+fn\s+{re.escape(fn_name)}\s*\(([^)]*)\)',
        re.S,
    )
    m = pat.search(src)
    if not m:
        return None
    is_naked = bool(m.group(1))
    # Also check if body uses naked_asm!
    body_start = m.end()
    body_peek = src[body_start : body_start + 250]
    if "naked_asm!" in body_peek:
        is_naked = True
    return m.group(2), m.group(3), is_naked


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inventory", type=Path, help="Write resolved detour sites to a new JSON file")
    args = parser.parse_args()
    if not FROSTBITE_BIN.is_file():
        if args.inventory is not None:
            parser.error(f"cannot export inventory: {FROSTBITE_BIN} not found")
        print(f"SKIP: {FROSTBITE_BIN} not found")
        return 0

    pe = PeImage(FROSTBITE_BIN)
    rs_files = sorted(SRC_ROOT.rglob("*.rs")) + sorted(BOTS_SRC_ROOT.rglob("*.rs"))
    addrs, prologues = collect_constants(rs_files)

    call_re = re.compile(
        r"install_detour\s*\(\s*([^,]+?)\s*,\s*&?\s*([^,]+?)\s*,\s*([A-Za-z0-9_:]+)\s+as\s+\*const\s+c_void",
        re.S,
    )

    checked = 0
    skipped = 0
    failures: list[str] = []
    sites: list[dict] = []

    for f in rs_files:
        raw = f.read_text(encoding="utf-8")
        clean = strip_comments(raw)
        rel = f.relative_to(REPO_ROOT)
        for m in call_re.finditer(clean):
            addr_expr = m.group(1).strip()
            pro_expr = m.group(2).strip()
            fn_expr = m.group(3).strip().split("::")[-1]

            # Resolve address
            va: int | None = None
            if addr_expr.startswith("0x") or addr_expr.startswith("0X"):
                va = int(addr_expr.replace("_", "").rstrip("usize"), 16)
            else:
                key = addr_expr.split("::")[-1]
                va = addrs.get(addr_expr) or addrs.get(f"{f.stem}::{key}") or addrs.get(key)

            if va is None:
                skipped += 1
                continue

            # Resolve detour function signature
            sig = find_detour_fn(clean, fn_expr)
            if sig is None:
                # Dynamic/closure/asm-stub pointer (e.g. `stub` allocated at runtime)
                skipped += 1
                continue

            abi, params, is_naked = sig
            if is_naked:
                skipped += 1
                continue
            expected_ret = rust_expected_ret_bytes(abi, params)

            # Check prologue bytes if literal/const resolved
            pro_key = pro_expr.split("::")[-1]
            pro_bytes = prologues.get(pro_expr) or prologues.get(f"{f.stem}::{pro_key}") or prologues.get(pro_key)
            prologue = "unresolved"
            if pro_bytes is not None:
                actual_pro = pe.read(va, len(pro_bytes))
                prologue = "match" if actual_pro == pro_bytes else "mismatch"
                if actual_pro != pro_bytes:
                    failures.append(
                        f"{rel}: {fn_expr} @ {va:#010x} prologue mismatch: "
                        f"expected {pro_bytes.hex(' ')}, frostbite.bin has {actual_pro.hex(' ') if actual_pro else 'UNMAPPED'}"
                    )

            # Check epilogue ret N
            rets = pe.find_ret_bytes(va)
            if not rets and va in KNOWN_TAIL_CLEANUP:
                rets = {KNOWN_TAIL_CLEANUP[va]}

            checked += 1
            if args.inventory is not None:
                if not rets:
                    cleanup = "no-reachable-return"
                elif rets == {expected_ret}:
                    cleanup = "match"
                else:
                    cleanup = "mismatch"
                sites.append({
                    "rva": va - pe.image_base, "source": rel.as_posix(), "detour": fn_expr, "abi": abi,
                    "verification": {"prologue": prologue, "return_cleanup": cleanup,
                                     "expected_ret": expected_ret, "observed_rets": sorted(rets)},
                })
            if not rets:
                print(f"  WARN  {rel}: {fn_expr} @ {va:#010x} ({abi}, expect ret {expected_ret}) -> no reachable ret found (tail-call/mid-fn)")
                continue

            if expected_ret not in rets or len(rets) > 1:
                failures.append(
                    f"{rel}: {fn_expr} @ {va:#010x} ABI MISMATCH: "
                    f"Rust `extern \"{abi}\"` expects `ret {expected_ret}`, "
                    f"frostbite.bin has `ret {sorted(rets)}`"
                )
            else:
                print(f"  OK    {rel}: {fn_expr} @ {va:#010x} ({abi}, ret {expected_ret})")

    if args.inventory is not None:
        report = {"schema": "opfor.detour-inventory.v1", "image_sha256": hashlib.sha256(pe.data).hexdigest(),
                  "preferred_base": pe.image_base, "skipped": skipped,
                  "sites": sorted(sites, key=lambda row: (row["rva"], row["source"], row["detour"]))}
        try:
            with args.inventory.open("x", encoding="utf-8") as stream:
                json.dump(report, stream, indent=2)
                stream.write("\n")
        except OSError as error:
            print(f"ERROR: cannot write detour inventory: {error}", file=sys.stderr)
            return 2

    print(f"\n[Gate 1 ABI Check] verified={checked}, dynamic/skipped={skipped}, failures={len(failures)}")
    if failures:
        print("\nFAILURES:")
        for err in failures:
            print(f"  - {err}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
