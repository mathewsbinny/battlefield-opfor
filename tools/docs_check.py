"""docs_check: the knowledge base's link, anchor and hygiene checker (round KB1, 2026-11-28).

    python tools/docs_check.py [--hygiene] [--quiet] <file-or-folder>...
    python tools/docs_check.py --self-test

For every Markdown file under the given paths it checks:

- links: every relative link ([text](path), ![alt](path), [id]: path) names a file or folder that exists. Links
  with a scheme (https:, mailto:) are not fetched. Code spans and fenced code blocks hold no links.
- anchors: a #fragment on a link to a Markdown file (or to the same file) names one of its headings, slugged the
  way GitHub slugs them (lower case, punctuation dropped, spaces to hyphens, -1, -2 for repeats), or an explicit
  <a id="..."> / <a name="...">.
- hygiene (with --hygiene): no decompiler auto-names (FUN_, DAT_, LAB_, PTR_ followed by six or more hex digits,
  param_ or undefined followed by a digit), no absolute paths into a user profile, no e-mail addresses. The rules
  are docs/README.md's "What never goes in here".

It prints "path:line: problem" for each problem and exits 1 if there was any. Standard library only.
"""
from __future__ import annotations

import os
import re
import sys
import unicodedata
from urllib.parse import unquote

SKIP_DIRS = {'.git', 'target', 'node_modules', '__pycache__'}


def collect(path: str, out: list[str]) -> None:
    if os.path.isfile(path):
        if path.lower().endswith('.md'):
            out.append(path)
        return
    for root, dirs, files in os.walk(path):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
        out.extend(os.path.join(root, f) for f in sorted(files) if f.lower().endswith('.md'))


def prose_lines(text: str) -> list[tuple[int, str]]:
    """Lines outside fenced code blocks, with 1-based line numbers."""
    out = []
    fence: tuple[str, int] | None = None
    for i, line in enumerate(text.splitlines(), 1):
        t = line.lstrip()
        m = re.match(r'(`{3,}|~{3,})', t)
        if m:
            run = m.group(1)
            if fence is None:
                fence = (run[0], len(run))
                continue
            if run[0] == fence[0] and len(run) >= fence[1] and not t[len(run):].strip():
                fence = None
                continue
        if fence is None:
            out.append((i, line))
    return out


def strip_code_spans(line: str) -> str:
    """The line with inline code spans blanked (same length)."""
    out = list(line)
    i = 0
    n = len(line)
    while i < n:
        c = line[i]
        if c == '\\':
            i += 2
            continue
        if c == '`':
            run = len(line[i:]) - len(line[i:].lstrip('`'))
            j = i + run
            close = -1
            while j < n:
                if line[j] == '`':
                    r2 = len(line[j:]) - len(line[j:].lstrip('`'))
                    if r2 == run:
                        close = j
                        break
                    j += r2
                else:
                    j += 1
            if close >= 0:
                for k in range(i, close + run):
                    out[k] = ' '
                i = close + run
            else:
                i += run
            continue
        i += 1
    return ''.join(out)


REF_DEF = re.compile(r'^\s{0,3}\[([^\]]+)\]:\s*<?([^\s>]+)>?')


def link_targets(line: str) -> list[str]:
    s = strip_code_spans(line)
    m = REF_DEF.match(s)
    if m:
        return [m.group(2)]
    out = []
    i = 0
    while True:
        p = s.find('](', i)
        if p < 0:
            break
        j = p + 2
        depth = 1
        while j < len(s):
            if s[j] == '(':
                depth += 1
            elif s[j] == ')':
                depth -= 1
                if depth == 0:
                    break
            j += 1
        if j >= len(s):
            break
        inner = s[p + 2:j].strip()
        if inner.startswith('<'):
            target = inner[1:].split('>', 1)[0]
        else:
            target = inner.split()[0] if inner.split() else ''
        if target:
            out.append(target)
        i = j
    return out


def has_scheme(t: str) -> bool:
    if t.startswith('//'):
        return True
    m = re.match(r'([A-Za-z][A-Za-z0-9+.-]+):', t)
    return bool(m)  # a one-letter "scheme" is a drive letter, reported as an absolute path


def render_plain(h: str) -> str:
    h = re.sub(r'!\[([^\]]*)\]\([^)]*\)', r'\1', h)
    h = re.sub(r'\[([^\]]*)\]\([^)]*\)', r'\1', h)
    h = re.sub(r'\[([^\]]*)\]\[[^\]]*\]', r'\1', h)
    h = re.sub(r'</?[A-Za-z][^>]*>', '', h)
    h = h.replace('`', '')
    h = re.sub(r'\\([!-/:-@\[-`{-~])', r'\1', h)
    return h


def slug(h: str) -> str:
    out = []
    for ch in render_plain(h).strip().lower():
        cat = unicodedata.category(ch)
        if cat[0] in 'LMN' or ch in '_-':
            out.append(ch)
        elif ch == ' ':
            out.append('-')
    return ''.join(out)


ATX = re.compile(r'^ {0,3}(#{1,6})(?:[ \t]+(.*?))?[ \t]*$')
ANCHOR = re.compile(r'<a\s[^>]*?(?:id|name)="([^"]+)"', re.I)


def anchors(text: str) -> set[str]:
    found: set[str] = set()
    seen: dict[str, int] = {}
    lines = prose_lines(text)
    prev: tuple[int, str] | None = None
    for ln, line in lines:
        found.update(ANCHOR.findall(line))
        heading = None
        m = ATX.match(line)
        if m:
            h = m.group(2) or ''
            h = re.sub(r'(^|[ \t]+)#+$', '', h)
            heading = h
        elif prev and prev[0] + 1 == ln and re.match(r'^ {0,3}(=+|-{2,})[ \t]*$', line):
            pt = prev[1].strip()
            if pt and not re.match(r'[#|>]|[-*+] |\d+\. ', pt):
                heading = pt
        if heading is not None:
            base = slug(heading)
            n = seen.get(base, 0)
            found.add(base if n == 0 else f'{base}-{n}')
            seen[base] = n + 1
        prev = (ln, line)
    return found


_anchor_cache: dict[str, set[str]] = {}


def file_anchors(path: str) -> set[str]:
    key = os.path.normcase(os.path.abspath(path))
    if key not in _anchor_cache:
        with open(path, encoding='utf-8', errors='replace') as f:
            _anchor_cache[key] = anchors(f.read())
    return _anchor_cache[key]


def check_links(path: str, text: str) -> tuple[list[tuple[int, str]], int]:
    problems = []
    count = 0
    base = os.path.dirname(path)
    for ln, line in prose_lines(text):
        for target in link_targets(line):
            if has_scheme(target):
                continue
            count += 1
            part, _, frag = target.partition('#')
            part = unquote(part)
            frag = unquote(frag)
            if part.startswith('/') or re.match(r'[A-Za-z]:[\\/]', part):
                problems.append((ln, f'absolute link `{target}`'))
                continue
            dest = path if not part else os.path.normpath(os.path.join(base, part))
            if not os.path.exists(dest):
                problems.append((ln, f'broken link `{target}`'))
                continue
            if frag and os.path.isfile(dest) and dest.lower().endswith('.md'):
                if frag not in file_anchors(dest):
                    where = part or 'this file'
                    problems.append((ln, f'missing anchor `#{frag}` in `{where}`'))
    return problems, count


AUTO_NAME = re.compile(r'(?<![A-Za-z0-9])(?:FUN|DAT|LAB|PTR|SUB)_[0-9A-Fa-f]{6,}')
AUTO_PARAM = re.compile(r'(?<![A-Za-z0-9])(?:param_\d|undefined\d)')
PROFILE_PATH = re.compile(r'(?i)(?:[a-z]:[\\/]users[\\/]|/c/users/|/home/)(?=[^<%$*{\s])')
EMAIL = re.compile(r'[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}\b')


def check_hygiene(text: str) -> list[tuple[int, str]]:
    problems = []
    for ln, line in enumerate(text.splitlines(), 1):
        for m in AUTO_NAME.finditer(line):
            problems.append((ln, f'decompiler auto-name `{m.group(0)}`'))
        for m in AUTO_PARAM.finditer(line):
            problems.append((ln, f'decompiler name `{m.group(0)}`'))
        for m in PROFILE_PATH.finditer(line):
            problems.append((ln, f'absolute path into a user profile (`{line[m.start():m.end() + 1]}`)'))
        for m in EMAIL.finditer(line):
            problems.append((ln, f'e-mail address (`...@{m.group(0).split("@", 1)[1]}`)'))
    return problems


def self_test() -> None:
    assert slug('Round reports (2026-11-27, static research for battlefield-opfor)') == \
        'round-reports-2026-11-27-static-research-for-battlefield-opfor'
    assert slug("The `ww2` profile: what's in it?") == 'the-ww2-profile-whats-in-it'
    assert slug('[Link](x.md) and **bold**') == 'link-and-bold'
    assert slug('A / B') == 'a--b'
    a = anchors('# A\n## A\n### A\n')
    assert {'a', 'a-1', 'a-2'} <= a
    assert anchors('Title\n=====\n') == {'title'}
    assert link_targets('`[x](y.md)` and [z](w.md)') == ['w.md']
    assert len(prose_lines('```\n[x](y.md)\n```\n[a](b.md)\n')) == 1
    assert len(check_hygiene('FUN_00557150 and param_1, undefined4')) == 3
    assert not check_hygiene('the FUNC_ table, undefined behaviour, `<user-profile>`')
    assert len(check_hygiene('mail someone@example.com')) == 1
    assert not check_hygiene('`@name` and crate@1.2')
    print('docs_check self-test: ok')


def main(argv: list[str]) -> int:
    hygiene = '--hygiene' in argv
    quiet = '--quiet' in argv
    if '--self-test' in argv:
        self_test()
        return 0
    roots = [a for a in argv if not a.startswith('--')] or ['.']
    files: list[str] = []
    for r in roots:
        collect(r, files)
    problems = links = 0
    for f in files:
        with open(f, encoding='utf-8', errors='replace') as fh:
            text = fh.read()
        found, n = check_links(f, text)
        links += n
        if hygiene:
            found += check_hygiene(text)
        for ln, msg in sorted(found):
            print(f'{f}:{ln}: {msg}')
        problems += len(found)
    if not quiet:
        print(f'docs_check: {len(files)} files, {links} links, {problems} problems', file=sys.stderr)
    return 1 if problems else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
