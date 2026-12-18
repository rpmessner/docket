---
id: docket-ewl
title: "Account coordinator self builds as building"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 341."
---

## For you
A coordinator self build (dispatch launch.py go TICKET --self) has no build terminal, so docket ready reports stale_claim and docket check says 'claimed, nothing running'; the stalled-Go stop hook then blocks the coordinator until it records a hand hold. Proposal from the skills coordinator (sk-73e): docket accounts an in_progress ticket as building, with the coordinator as its terminal, when its loop document has '- Author: coordinator' and its '- Coordinator:' terminal is live. The skills side makes launch.py --self claim the ticket.

## Why now
Coordinators on docket and skills now run self builds (owner: builds in Claude Code or agy while pi has no model), and each needs a hand hold today.

## Touches
Stale-claim and running checks in docket ready and docket check; the loop document fields they read.

## Leaves alone
Ordinary builds with a build terminal; hold and question semantics.

## How to check
A ticket in_progress with a loop doc naming Author: coordinator and a live Coordinator terminal is not stale_claim and not 'claimed, nothing running'; with the coordinator terminal gone, it is.

## Risk or cost
Small; a dead coordinator must still surface as stalled.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
