---
id: docket-nwi.24
title: "Slot grants: rounds that end between reads, and launches idle before working"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.23"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 434."
stage: "end"
---

## For you
Two cases docket-nwi.23 left open: a fix round sent into an existing terminal that starts and ends between docket's reads still lapses its grant (and pauses the project); and a launch that reports idle before its first working turn uses and frees its grant, then is reported as started without a grant when it starts working.

## Why now
Named in docket-nwi.23's report as outside its agreed scope; fixing either needs docket to remember which terminal and turn a grant went to.

## Touches
How a grant is matched to a start: terminal and turn identity recorded at grant or start time.

## Leaves alone
New builds and design rounds first seen in any state (done in nwi.23); the running count.

## How to check
Fixtures: a round whose terminal goes done → working → done between two reads uses its grant without a lapse; an idle-then-working launch logs no ungranted warning.

## Risk or cost
Medium; touches slot history.

## Visual change
No

## Notes
- 2026-12-19 user: Built and gated at bf9af5ef (gate exit 0) on top of nwi.23's commits. Publish after #426 merges: merge the work branch, re-run the gate, then closeout publish.
