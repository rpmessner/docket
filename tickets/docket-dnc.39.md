---
id: docket-dnc.39
title: "A go mark on a stale in_progress ticket reaches nobody"
type: bug
status: closed
priority: 1
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "A go-marked ticket with a stale in_progress claim is ready and wakes the coordinator when Herdr reports no terminal for it; checked in a scratch repo against store marks; gate passes."
---

## Problem
Reported by the skills coordinator, 2026-12-13. The owner set Go on a ticket whose status was in_progress from an old claim (no live terminal labelled ticket=<id>). `docket ready --go` omitted it and the window sent no "[docket] ready" wake-up, so his instruction reached no coordinator until someone reset the status by hand. The spec already says building means a live Herdr terminal carries the label, with status in_progress only as the fallback when Herdr is not running; readiness does not follow that rule.

## Acceptance
- [ ] With Herdr reachable, a ticket whose status is in_progress but has no live terminal labelled for it is treated as not building: it appears in `ready` and `ready --go` when otherwise ready, and a go mark on it sends the wake-up
- [ ] The window shows such a ticket as a stale claim (not Building), with the fact visible on its card and drawer
- [ ] With Herdr unreachable the fallback is unchanged (in_progress counts as building) and `ready --go` says the answer is uncertain
- [ ] `docket check` lists stale claims
- [ ] The skills stopgap (skills/dispatch/scripts/go-state.py) can be deleted: say so in the report for the skills coordinator
