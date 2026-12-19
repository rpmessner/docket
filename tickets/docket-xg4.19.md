---
id: docket-xg4.19
title: "Spec: where withdrawn questions live"
type: decision
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Spec approved (docket-q-30662d0608b87d6c); build filed as docket-xg4.27. Spec text on branch spec/docket-xg4.19-withdrawn, lands with that build."
---

## For you
Needs /tight-spec before building. Neon critique F6 in notes/2026-12-17-audit-neon-design-critique.md: Under "Nothing is waiting on you", withdrawn question cards render at full weight with Recommended and evidence, reading as live questions (captures 01-07).

## Why now
Owner triage of the Neon critique (docket-q-b562fea128b5d79a) sent this to a tight spec.

## Touches
Questions tab and the Answered archive.

## Leaves alone
Everything outside the touched area; the straightforward fixes ticketed as other docket-xg4 children.

## How to check
A tight spec exists and the owner approved it; build tickets are filed from it.

## Risk or cost
Product decision; visual changes go through mockups.

## Visual change
Yes

## Notes
- 2026-12-17 user: Build ticket: docket-xg4.27 (the close reason's ticket ID was lost to a write-lock race).
