---
id: docket-boo.17
title: "Narrow Home shows tickets in the first screen"
type: task
status: closed
priority: 2
parent: docket-boo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #684: narrow Home shows tickets in the first screen"
---

## For you
In a narrow window, Home shows real tickets in the first screen: empty lanes take less room, and On deck lists approved tickets even while Herdr is down.

## Why now
docket-boo.16 found that at 1276 × 692, with Herdr and the forge down, Home shows only empty Building and Finishing up boxes, On deck stuck on "Working out the order…", and Blocked's heading; its rows start below the fold. The Board listed Ready tickets in the same case. The owner accepted that as a known gap in docket-q-1af519bf3cbc9691 and asked for this follow-up.

## Touches
- How Home's lanes stack in a narrow window, and how much room an empty lane takes
- On deck when Herdr can't be reached

## Leaves alone
- The folded outage warning from docket-boo.16
- Wide windows, where the four lanes sit side by side

## How to check
At 1276 × 692 with Herdr and the forge down and eight projects, Home for all projects shows at least one ticket row without scrolling, and On deck lists approved tickets instead of "Working out the order…".

## Risk or cost
Small to medium. You pick the layout from pictures before it is built.

## Visual change
Yes

## Details
Pictures and numbers: builds/docket-boo.16/report.md and its evidence/extra diagnostic pictures.

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
