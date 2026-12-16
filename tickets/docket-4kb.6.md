---
id: docket-4kb.6
title: "Graph: the epic counter says 2/6 when only two epics can be reached"
type: bug
status: closed
priority: 2
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 222 merged: Graph counter counts the epics its arrows reach; gate 0; installed at 7f8413e."
---

## For you

The counter beside the Graph's arrows tells the truth: its total is the number of epics the arrows step through.

## Why now

You reported it on 2026-12-15 with a screenshot: "the epic arrows list 2/6 but we can only see 2". The total and the list the arrows walk come from different sets (probably all epics against only those shown).

## Touches

The counter's number, or which epics the arrows reach, whichever is wrong. Start by reproducing it in a test with six epics of which some are finished, parked or empty.

## Leaves alone

The Graph's layout and controls' look (a separate ticket).

## How to check

With six epics of which two are shown: the counter reads 1/2 and 2/2, or the arrows reach all six; the Epic map shows the same number.

## Risk or cost

Small. The fix must say which set is right, from the spec.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Created without an approved epic
