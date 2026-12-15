---
id: docket-tsq
title: "Stalled: a Go ticket blocked by an open dependency is accounted for by it"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "A Go ticket blocked by an open, approved ticket is accounted as blocked_by and shown as Waiting on it; only the front of a chain can be stalled; parked, missing or unapproved blockers are still reported. Gate 0."
---

## For you
An approved ticket that is waiting on another open ticket stops being reported as stalled; it is shown as waiting on that ticket instead.

## Why now
On 2026-12-15 two coordinators hit this: docket-4bo.16 (blocked by docket-4bo.13 and docket-4bo.15) and the skills ticket sk-h7n (blocked by docket-9fj) each had your Go and an open dependency. `docket stalled` called them stalled, and `docket hold --waits-on` refused because the ticket was blocked, so there was no way to account for them except replacing the dependency with a hold.

## Touches
- `docket stalled` and the stalled count in the window: a Go ticket blocked by an open dependency is accounted for by that dependency
- The reason shown for such a ticket: "Waiting on" and the blocking ticket's ID and title
- The JSON agents read: a named kind for this case, so the stop check and the skills can tell it from a real stall

## Leaves alone
- Tickets with no open dependency: stalled exactly as today
- Holds, and what `docket hold` accepts
- A dependency on a ticket that is closed, parked or without Go: still reported, since nothing will move it

## How to check
Give a ticket Go and a dependency on an open, approved ticket: it is not in `docket stalled` and shows what it waits on. Close the dependency: the ticket becomes ready. Point the dependency at a Backlog ticket: it is reported, naming the parked blocker.

## Risk or cost
A chain of blocked tickets could hide a real stall at its root; the root must still be reported.

## Visual change
No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
