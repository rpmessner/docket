---
id: docket-06e
title: "Ready notice sometimes arrives late or not at all for a ticket approved minutes after filing"
type: bug
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 264 at ae1aa94; no fault found in docket; three pin tests; tests only, nothing to install."
---

## For you

Find out why a coordinator sometimes gets no "ready" line when you approve a ticket it filed minutes earlier, and fix it if it is a fault. Seen twice on 2026-12-16 in the skills project: once the line came only after the coordinator had already launched the build from its stop check, once (approved 19:11:35Z) it never came. Nothing was lost, because the stop check caught both.

Unproven guess from reading `crates/docket-window/src/wake.rs`: the first send is refused while the coordinator is between turns, and the retry is withdrawn because the ticket is building by then. If so it is working as designed and this closes with that explanation.

## How to check

A window test reproduces the sequence (ticket filed by the coordinator, approved within minutes, coordinator idle at the moment of approval) and shows either one ready line or a stated reason for none. If it was a fault, the test fails before the fix.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
