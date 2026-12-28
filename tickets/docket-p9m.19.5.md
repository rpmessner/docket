---
id: docket-p9m.19.5
title: "Collisions: review the pilot, then one enforced week if you agree"
type: task
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: ["docket-p9m.19.3","docket-p9m.19.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-27
close_reason: "Stopped by the owner (docket-q-d6d218323a8a555d): 'the time saved in fewer merges seems to have been dwarfed by time cost in tasks blocking other tasks'. Enforcement stays off; evidence kept in builds/docket-p9m.19.4/week-end.json and builds/docket-p9m.19.5/decision.md and report.md."
stage: "end"
---

## For you
You see which collisions the pilot would have prevented and which disjoint work it would have delayed, and decide whether to enforce for a week.

## Why now
Spec docs/specs/collision.md and its design pack (PR #459), approved in docket-q-18b3fc71b94b6f2b; breakdown approved in docket-q-6a572343102545e9. Full slice in builds/docket-p9m.19/report.md. (slice F).

## Touches
Review misses, unknowns and needless waits against the score-only week; with your approval, enable enforcement for a week and repeat the measurement; keep rollback to score-only one switch away.

## Leaves alone
Wider area locks, file splits and merge policy. If you decline or the evidence is thin, enforcement stays off and the reason is recorded.

## How to check
Your decision is recorded before the switch. The enforced week compares median and p90 collision wait, idle capacity with eligible disjoint work, and send-backs per 100 landed PRs against the score-only week. Rollback removes blocking and keeps the evidence.

## Risk or cost
Medium: blocks real builds for a week.

## Visual change
No
