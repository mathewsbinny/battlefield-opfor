---
title: 0008. The ported games default to Dx10 and Dx11
type: decision
audience: developer
status: accepted
owner: host
last-reviewed: 2026-12-11
decided: 2026-12-04
---
# 0008. The ported games default to Dx10 and Dx11

## Context
BFBC2 for PC renders through Direct3D 9, 10 or 11. The ported games (BFBC1, BF1943, Onslaught) need their Xbox 360
shaders translated for each API. Direct3D 9 allows only 16 samplers per pass, which forces cuts some shaders cannot
take faithfully. On 2026-12-04 the user scoped faithful shaders to Dx10 and Dx11 for bfo's completion.

## Decision
Faithful shaders are required on Dx10 and Dx11. The ported games run on Dx11 or Dx10 by default. A player may still
choose Dx9, and is told that the ported games' Dx9 path is not faithful. Dx9 parity for the ported games is medium
term.

## Consequences
- The hub and Setup steer the ported games off Dx9 with a notice, and the host writes an explicit `DxVersion` for
  them: `GFX-01`.
- Until Dx9 parity, the ported games' Dx9 path keeps the shaders it has today: `GFX-02` (medium term).
- A study of Vulkan through DXVK is medium term: `GFX-03`.
- See [rendering and shaders](../dev/explanation/engine/rendering-and-shaders.md).

## Alternatives considered
- Translate every shader for Dx9 first: rejected for v1. The sampler limit makes it the costliest path for the fewest
  players.
