---
id: docket-boo.16
title: "Home keeps tickets on screen when Herdr or the forge is down"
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
close_reason: "Merged in #683: Home folds read warnings into one line with Details; narrow lanes follow in docket-boo.17"
---

## For you
When Herdr or the forge can't be reached, Home's warnings fold into one line with Retry and a way to see each project's reason, so the tickets stay on screen.

## Why now
In docket-boo.9's speed check, with Herdr and the forge unreachable, the notices filled Home and no ticket rows showed on warm switches. The owner accepted that as a known gap in docket-q-78b3cef9e7cf256d.

## Touches
- Home's outage and read-failure notices
- The shared notice row other tabs use, if Home shares it

## Leaves alone
- What each notice says and its Retry
- How docket reads Herdr and the forge

## How to check
With Herdr and the forge unreachable, open Home for all projects: ticket rows show in the first screen, one warning line with Retry sits above them, and opening it lists each project's reason. Switching to all projects shows rows as quickly as the Board did (docket-boo.9's outage case).

## Risk or cost
Small. You pick the layout from pictures before it is built.

## Visual change
Yes

## Details
Measured in builds/docket-boo.9/report.md (round 2, outage case).

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
