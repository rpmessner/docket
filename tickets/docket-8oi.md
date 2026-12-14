---
id: docket-8oi
title: "Approved work that cannot start because the build limit is unset or reached has no accounted state"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-0dt
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Approved work that cannot start because the build limit is unset or reached reads waiting_for_slot (why limit_unset or limit_reached) in ready --go, stalled, capacity and the window; it is accounted, not stalled, and coordinators are not notified; tested for unset, global and repo limits, overflow order and unknown liveness; gate exits 0. Open: the limit is read, not reserved, so two coordinators can race for one slot."
---

## What happens
Found by the skills coordinator reviewing docket-0dt (pull request 140) before install, 2026-12-14. With docket-0dt, an approved ticket that cannot start because no build limit is set, or because the limit is reached, still reads `unclaimed` in `ready --go --json` and is not accounted in `stalled --json`. The house rule is that every approved ticket leaves a coordinator turn building, held or waiting on the owner, and docket-0dt removes private capacity holds. So the Stop hook would tell coordinators to act on work they are not allowed to start, for ever.

Pull request 140 must not be installed until this is in.

## What to build
One accounted state with a stable name, the same in both commands:
- `ready --go --json` pickup and `stalled --json` accounted.kind: `waiting_for_slot`, with `why`: `limit_unset` (the owner has not chosen a number) or `limit_reached` (running builds hold every slot).
- It applies only to a ticket that would otherwise be `unclaimed` and is not in capacity `next`. Everything earlier in the precedence table (working build, questions, steps, holds, pull requests, stopped terminals) still wins. Herdr unavailable stays as today (unknown is not waiting).
- Per-repo limit reached counts as `limit_reached`.
- The window: Go tab and Board show these as waiting for a slot (or for the limit to be set), not as Ready work nobody picked up; `limit_unset` points at the Builds control.
- Spec precedence table (decision 39) and README JSON updated; the names listed in the report for the skills repo.

## Acceptance
- [ ] Table-tested across the three commands with fake snapshots: unset; reached globally; reached per repo; room available; Herdr unavailable
- [ ] `stalled` exits clean when the only approved work is waiting for a slot
- [ ] Rendered test at 658 and 1198
- [ ] Built on the docket-0dt branch so the two install together

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
