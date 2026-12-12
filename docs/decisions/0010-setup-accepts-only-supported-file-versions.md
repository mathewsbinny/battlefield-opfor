---
title: 0010. Setup accepts only the game file versions bfo is built for
type: decision
audience: developer
status: accepted
owner: setup
last-reviewed: 2026-12-11
decided: 2026-12-04
---
# 0010. Setup accepts only the game file versions bfo is built for

## Context
The host patches BFBC2's executable at fixed addresses, and the ports read the console files byte by byte. A
different build of any input moves those addresses and layouts. BFBC2 PC build 795745 was already the only supported
build. On 2026-12-04 the user extended the rule to every player-supplied file.

## Decision
Setup accepts exactly the versions of the player's files that bfo uses today: BFBC2 PC build 795745, and one known
version each of the Vietnam DLC, the BFBC1 disc image, the BF1943 file and the Onslaught file. Setup identifies each
by its hash and refuses any other version with a clear message.

## Consequences
- Detection and testing stay small: one version per input.
- Setup records the hashes and the refusal messages: `SETUP-06`.
- Supporting another version is new work with its own proof, never a silent fallback.

## Alternatives considered
- Accept any version and detect differences at run time: rejected. A wrong address in the host crashes the game far
  from the cause.
