---
id: docket-nwi.64
title: "Add time bounds and project totals to docket capacity report"
type: feature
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
close_reason: "Merged in #640"
stage: "end"
---

## For you
The slot-wait report can answer 'how did last week go' by itself, without a hand-made projection.

## Why now
docket-nwi.22 had to project the history in a scratch directory, because `docket capacity report` reads the whole log and reports only project-by-job-kind rows, and percentiles can't be combined from those rows.

## Touches
- `docket capacity report`: a time window (start and exclusive end) and a project rollup that pools samples before computing percentiles.
- Keep the state carried in from before the window.

## Leaves alone
- Slot records, grants and limits.

## How to check
A fixture with waits crossing both window edges and several job kinds gives the same figures as the projection script in notes/2026-12-27-check-build-slots-live-week.md.

## Risk or cost
Read-only command; low.

## Visual change
No

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
