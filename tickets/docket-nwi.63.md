---
id: docket-nwi.63
title: "Find why slot waits run long (live-week p90 misses its 10-minute target)"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: docket-nwi.22
labels: []
created: 2026-12-27
closed: 2026-12-27
close_reason: "Merged in #637"
stage: "end"
---

## For you
Most projects waited far longer than 10 minutes for a build slot in the first live week. This finds out why before anyone changes the rules.

## Why now
docket-nwi.22's live-week check (notes/2026-12-27-check-build-slots-live-week.md) found these slot-wait p90s: docket 4 h 2 min, skills 1 h 1 min, dotfiles 43 min, foreman 53 min. Only form-engine met the target, at 23 s.

## Touches
- Analysis of the wait history: new starts and design rounds in docket, new starts in skills and foreman, new starts and fix rounds in dotfiles.
- Check full capacity, grant lapses and gaps between rank reads.

## Leaves alone
- The slot rules themselves, until the cause is known.

## How to check
A note naming the cause of each long tail with evidence from the history, and proposed changes. After any fix, repeat the same week measurement.

## Risk or cost
Analysis only.

## Visual change
No

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
