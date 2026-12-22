---
id: docket-nwi.30
title: "Slot ranking replays the same inputs every 3 seconds when nothing changed"
type: task
status: closed
priority: 3
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: docket-6fl
labels: []
created: 2026-12-20
closed: 2026-12-22
close_reason: "Merged as pull request 488: the idle window reuses the last slot rank while nothing it ranks from has changed, instead of reranking on every poll."
stage: "end"
---

## For you
An idle window spends almost nothing on slot ranking when no ticket, build or history changed since the last rank.

## Why now
docket-6fl (2026-12-20) brought idle background CPU from 28% to 5% in a scratch window, but disabling ranked slots still cut it from 6.25% to 3.44%: each 3 s rank reads about 300 ticket bodies and replays the history in memory even when its inputs are unchanged (builds/docket-6fl/report.md).

## Touches
The slot reader: skip or reuse a rank when its inputs (tickets, holds, Herdr builds, history tail, limits) are unchanged, while keeping grants and expiry timing exact.

## Leaves alone
Rank policy, grants, the history format, poll intervals.

## How to check
In 6fl's scratch probe, idle background CPU with ranking on is within about 1 point of ranking off, and grants still expire and move at the same moments in the slot tests.

## Risk or cost
Medium: a stale cached rank could hold a slot wrongly; expiry must still fire on time.

## Visual change
No
