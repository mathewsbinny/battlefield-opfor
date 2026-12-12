---
title: 0018. The OPFOR repository is retired
type: decision
audience: developer
status: accepted
owner: docs
last-reviewed: 2026-12-12
decided: 2026-12-11
---
# 0018. The OPFOR repository is retired

## Context
Before battlefield-opfor, the project lived in one local repository, project-opfor-bfbc2 ("OPFOR"). It held a C++
DLL loaded into the stock game, Python port pipelines and the research notes. battlefield-opfor's engine host, the
tool suite's Rust pipelines and xenolith replaced every part of it, and it was never published. On 2026-12-11 the user
approved its retirement.

## Decision
project-opfor-bfbc2 is retired. Its full history is kept in a private archive and is never published. No repository
reads its folder.

## Consequences
- Code comments that say a site or a function was "ported from" OPFOR stay: they are provenance, and the archive
  resolves them.
- The docs mention OPFOR only where a fact still needs it, as "the retired OPFOR repository" or "the retired OPFOR
  DLL", with no path or link. The host-patch pages keep a few comparisons with the retired DLL where they explain a
  defect.
- The tool suite's spec keeps its pinned citations of OPFOR commits; the suite reads them from the archive.
- The product name stays: Battlefield OPFOR, `OPFOR.exe`, `OPFOREngine.exe` and the `opfor-*` crates are this
  repository's own.

## Alternatives considered
- Publish OPFOR's history: rejected. It was always local only, by the user's rule, and nothing needs it public.
- Keep the folder in place: rejected. Some tools still fell back to it when no other root was set, and it held only
  history.
