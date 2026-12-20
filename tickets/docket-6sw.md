---
id: docket-6sw
title: "Carry the pairing ceremony between the approving and recording windows"
type: task
status: closed
priority: 2
parent: null
blocked_by: ["docket-6wr"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-20
close_reason: "Merged as pull request 464."
stage: "end"
---

## For you
The pairing sheet (docket-6wr) can actually pair my_mac and the desktop: its code comparison and confirmations travel between the two windows over the far transport, instead of stopping at 'unavailable'.
## Why now
docket-6wr's build found that core has the pairing primitives (contributions, transcript, possession signature, ceremony check, trust store pin and revoke) but nothing carries contributions and confirmations between machines; 'docket pull pair' only lists pairings. 6wr builds the sheet behind a trait wired to unavailable.
## Touches
New far operations for the pairing exchange (a new wire surface, reviewed like docket-4bo.12 and 4bo.15), wiring docket-6wr's exchange trait to them, and docs/specs/signed-far-approval.md.
## Leaves alone
The approval protocol (docket-vbl); the rule 1 gate stays closed until docket-sh3.6.
## How to check
Two scratch machines with the gate opened for the test: both sheets show the same code, both confirm, both trust stores pin each other; cancelling or expiry on either side pins nothing.
## Risk or cost
High: security-relevant wire surface; needs owner review of the operations.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
- 2026-12-18 user: 2026-12-18: the exchange also carries each machine's name (the approving side's name has no source today: hc lists only remote machines), so the pairing sheet can show it instead of 'this window'.
- 2026-12-19 user: Coordinator, 2026-12-19, from docket-6wr's build: the unavailable production key provider is a no-op on destroy, so 6wr's approving unpair path is not evidence that a hardware key is destroyed. Cover real key destruction on unpair here.
