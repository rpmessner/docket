---
id: docket-std
title: "Find what spends the second GitHub GraphQL allowance every hour"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-s24.1
labels: ["research","wayfinder:research"]
created: 2026-12-26
closed: 2026-12-26
close_reason: "Results accepted"
stage: "review"
---

## For you
You know which program spends the GitHub allowance that keeps refusing docket's reads, and whether it can be cut.

## Why now
Since #607 the interaction log records each refusal with two readings (`~/.local/state/docket/events.jsonl`, kind github_refused). They disagree: at 2026-12-26 ~00:33 EST, `rate_limit` said graphql used=1054 of 5000, reset 1798265114, while the refused call's own headers said used=5000, remaining=0, reset 1798263767. Same user ID. So a second GraphQL allowance with its own hour window runs out, and docket's reads (and publish's pull request step) are refused until it resets, even after docket-s24 cut docket's own use.

## Touches
- A research note naming which client or token draws on that allowance (gh's own login, another app's token, Actions, the foreman runner, other machines), with the evidence
- A recommendation to cut it or move it

## Leaves alone
- docket's read schedule (docket-s24, done)

## How to check
The note shows the two counters side by side for at least one refused hour and names the client that moves the second one.

## Risk or cost
Reads only; no account changes without the owner.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
