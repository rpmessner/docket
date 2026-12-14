---
id: docket-cl2
title: "docket stalled counts a build terminal whose turn is done as building"
type: bug
status: deferred
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

## What happens
Reported by the dotfiles coordinator, 2026-12-14: build dot-8d6 finished at 11:01, its report message to the coordinator was refused (the coordinator terminal was blocked on a question) and the build stopped. `docket stalled` kept showing dot-8d6 as accounted (building) for 90 minutes because a live terminal carried the ticket label, so the Stop hook that relies on it did not fire and the owner had to notice.

## Expected
A ticket whose only labelled terminal is live but has ended its turn (native status done or idle, not working) is not accounted as building: report it as its own kind (for example finished, report not accepted) so `stalled`, `ready --go` pickup and the window show it needs the coordinator.

## Acceptance
- [ ] A fake snapshot with a done-turn build terminal yields the new kind in `stalled --json` and in `ready --go --json` pickup
- [ ] The window shows it distinctly from building
- [ ] Spec updated
