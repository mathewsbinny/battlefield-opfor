# Navigation research

The suite's NavKit research narratives (AI path data for BFBC2's Kynapse runtime), moved here from the suite in round
KB2 (2026-11-28). The current truth on navigation is [../../engine/ai-navkit.md](../../engine/ai-navkit.md) and the goal
[../../goals/navkit-parity.md](../../goals/navkit-parity.md); the normative rules are the suite's `spec/formats/hpd.md`,
`spec/transforms/kynapse_generation.md` and `spec/transforms/navkit.md`. The suite keeps its research record
`<suite>/bfbc2-auto-navkit/research/KYNAPSE_SPEC.md` (cited by line from the spec) and the findings of
`CROSS_DOMAIN_ROUTES.md` sections 1 and 2.

**Status:** written (KB2, 2026-11-28). The documents are dated sources: their bodies are frozen.

| Document | Date | From (suite) | What |
|---|---|---|---|
| [NAVKIT_README_RESEARCH.md](NAVKIT_README_RESEARCH.md) | 2026-10-21 to 2026-11-28 | `bfbc2-auto-navkit/README.md`, "Standalone sampling" to "Plan and status" (0fa65ef0) | the offline sampler, land-vehicle path data, route islands, D lines and F cells, detailed zones and ladders, and NavKit's step-by-step plan with its history and next steps |
| [CROSS_DOMAIN_ROUTES.md](CROSS_DOMAIN_ROUTES.md) | 2026-10-26 | `bfbc2-auto-navkit/research/CROSS_DOMAIN_ROUTES.md` sections 3-8 (0fa65ef0) | routes across foot, land vehicle, boat and aircraft: the domains, the transitions, the planner, what the game and OPFOR's bot layer each do, how vehicle path data plugs in, what is implemented |

## Sources
The suite at main f7d5afd6 (2026-11-28); each document's origin line.
