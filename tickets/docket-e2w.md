---
id: docket-e2w
title: "End a foreman run when foreman is gone"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #691 (959e19fb)"
---

## For you
When foreman stops for good while a run is open, the owner or a coordinator can end that run in docket, so the ticket can be built by hand.

## Why now
The second foreman trial (2026-12-29) left two runs open in docket's connect ledger: fm-i8x and docket-b0g. With foreman disconnected, docket has no command to end them, and they don't clear on their own. Docket only stops a run while foreman is connected, when an instruction hold lands on its ticket. The open run blocks the coordinator: `docket slot ask docket-b0g fix_round` refuses with "already running".

## Touches
- The connect ledger: a way to end an open run with foreman disconnected, recording who ended it and why
- Slot reads that count open runs

## Leaves alone
- How a connected foreman's runs start, stop and finish

## How to check
With foreman disconnected and a run open for a ticket, end the run. `docket slot ask <ticket> fix_round` is then accepted, and reconnecting foreman doesn't restart the ended run.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
