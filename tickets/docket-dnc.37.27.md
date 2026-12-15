---
id: docket-dnc.37.27
title: "Detail view offers Mark go on a ticket the Graph already shows as Go (inherited from its epic)"
type: bug
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "One wording function for direct Go, inherited Go and no Go across detail, Board, Graph, List, Timeline and Go tab; inherited Go shows Go via <epic> with a secondary Keep Go action and no bare Mark go; rendered tests at 658 and 1198; gate exits 0 merged with dd290fb"
---

## What happens
Owner, 2026-12-14, on docket-dnc.37.25: the Graph node says Go and the detail view says "Go via docket-dnc.37", yet the button beside the title still reads Mark go, as if the ticket were not approved.

## Expected
One story per ticket. When Go is inherited from an approved epic the action must not read as if nothing is marked: show the state as Go, and either offer no button or one whose words say what it does (for example pin Go on this ticket so it survives the epic losing its mark). Same wording on the Board card, the Graph node, the Go tab and the detail view.

## Acceptance
- [ ] A ticket with inherited Go never shows a bare Mark go
- [ ] Direct Go, inherited Go and no Go are each shown the same way in every view; a rendered test covers the three in the detail view and on the Graph
