---
id: docket-boo.10
title: "Time in stage and fix round on cards"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.9"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-29
close_reason: "Merged in #682: Home cards show time in stage and fix round on the status line"
---

## For you
Cards say how long a ticket has been in its stage and which fix round it's on.

## Why now
A build in its third round for four hours looks the same as a new one today.

## Touches
- What docket reads from build records
- Home's cards and the command

## Leaves alone
- How build records are written

## How to check
Find a build that was sent back for fixes. Its card says the round and how long it has been in it.

## Risk or cost
Small. You pick from pictures before it is built, starting from layout B.

## Visual change
Yes

## Details
Decision 35, first half.

- [ ] Both come from build records; a record without them shows nothing
- [ ] A new stage or round restarts the time
- [ ] The number still gives way first on a narrow card

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
