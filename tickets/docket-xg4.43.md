---
id: docket-xg4.43
title: "Some Board cards show an empty line between the ticket id and the title"
type: bug
status: closed
priority: 3
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-23
close_reason: "merged #548 as 7d57b3890fa581061349d0f20b9ab908fb50254c"
stage: "end"
---

## For you
Every Board card puts its title right under its ticket id, with no stray empty line.

## Why now
Seen by the coordinator on 2026-12-20 in docket-xg4.37.1's native captures (made-up Atlas repo, 658 light, at both 40833877 and 171e6d37): the atlas-1.8 and atlas-1.4 cards leave an empty line between the id row and the title, while atlas-1.1, 1.2, 1.3 and 1.9 don't. Captures: builds/docket-xg4.37.1/evidence/board-slot/before-658-light.png and after-658-light.png.

## Touches
Board card layout: whatever reserves that row (likely an empty element such as a right-side note or a hidden line).

## Leaves alone
What a card says, its marks and lanes.

## How to check
Diagnose first: find what occupies the empty row on those cards and why only some cards get it. Then the same fixture at 1198 dark and 658 light shows no empty line on any card, with a rendered test pinning it.

## Risk or cost
Small.

## Visual change
Yes

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg, for docket-q-13770cf7b77d439d: the build recommends Copy beside the marks; I recommended Beside reason. The build confirms the 13 px lower ID on atlas-1.8 at rest is a deliberate result of the in-row placement, not a slip. Beside reason keeps IDs level, though longer reasons get less room to wrap. Neither option changes the 1198 px layout. Cause: Theme::card_number adds number::beside_number as a separate child, which wraps to its own row on narrow cards. builds/docket-xg4.43/report.md.
