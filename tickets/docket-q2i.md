---
id: docket-q2i
title: "Board: show in-flight tickets without an epic by name, not only as No epic counts"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-21m","docket-tn7"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 301 after the owner's Approve; installed and relaunched on the desktop at 4f201419."
---

## For you
On the Board you can see, by name, every ticket that is being built, waiting for review or waiting on you, even when it has no epic. Today a ticket like the far tab redesign (docket-21m) or Chat about this (docket-tn7) is only a "1" in the Building column of the single No epic tile, so substantial work in flight looks like it has disappeared.

## Why now
On 2026-12-17 the owner went looking for the remote layout work, found no epic for it, and concluded it had been lost. It was a no-epic bug three rounds into its build, visible only as a count. Owner, in owner-chat: "so that sounds like a gap into board visibiltiy".

## Touches
The Board's Outside epics section (docs/specs/docket.md, the No epic tile rule near decision 41). Options for the design round: list in-flight no-epic tickets by name inside or under the No epic tile; give each in-progress no-epic ticket its own tile next to the epics; or let the tile's lane counts open the tickets they count. The spec line changes to match whichever is picked.

## Leaves alone
How epics are tiled. Closed and Backlog no-epic tickets stay counted only. Graph and List, which already show tickets individually. The remote far Board reuses the same overview (docket-21m), so whatever is picked should apply there too, without extra far-specific work.

## How to check
With made-up projects holding two in-progress no-epic tickets, one ready one and many done ones, capture the Board at 658 and 1198: both in-progress tickets are readable by name without opening anything, the done ones stay a count, and the epic tiles are unchanged.

## Risk or cost
A long list of standalone tickets could push the epics down; the design has to cap it (for example in-progress and waiting-on-you only). Another Board layout change while docket-21m is matching far to Local.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
