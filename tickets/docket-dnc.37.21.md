---
id: docket-dnc.37.21
title: "Every open ticket has exactly one owner decision, and an undecided one is always on the Go tab"
type: bug
status: closed
priority: 1
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "One Decision type (Undecided, Go own or inherited, Backlog) built at load; raw fields private; Go tab lists every undecided open ticket with a Not ready yet group; Backlog with Go cannot be written and is reported by check; invariant and rendered tests and gate pass."
---

Owner, 2026-12-13: 'I still see lots of tasks in form-engine epics that aren't marked go, not backlogged and not in the go tab; I thought we were using the type system to make illegal states unrepresentable, and this seems illegal to me.'

## Found (form-engine, read only)
- fe-fax.12, fe-irb.2, fe-irb.3: open, no Go of their own or from an epic, not Backlog, and absent from the Go tab (its count is 0). Cause: Repository::waiting_go lists only tickets whose graph state is Ready; these three are blocked, so the owner is never asked.
- fe-djr.10: status deferred (Backlog) and a Go mark at the same time.
- Cause of both: the decision is two independent stored fields (go: Option<GoMark>, and status Deferred), so four combinations exist where three are meant, and each view filters on its own.

## Acceptance
- [ ] One type in docket-core for the owner's decision on an open ticket: Undecided, Go (own mark or inherited from an epic, saying which) or Backlog. Built in one place at load; every reader (Go tab, backlog, ready, capacity, pickup, board badges, CLI json) uses it and none reads the two fields directly. Ticket file format unchanged.
- [ ] Backlog with a Go mark cannot be written: say which wins for each owner action (Park, Mark go, Bring back) in a small table, and test each. An existing record in that state loads, is reported by docket check with the owner command that fixes it, and is shown as one decision, never both.
- [ ] The Go tab lists every Undecided open ticket that is not a container epic, whatever its graph state. Ready ones first as now; then a group for the rest (blocked, building without Go) that names what each waits on. Both Mark go and Backlog work on every row. The tab count is the number of rows.
- [ ] Invariant test over generated repos: every open non-container ticket is in exactly one of Go tab, Backlog, or carries Go.
- [ ] Reproduce first with a fixture shaped like the four tickets above; rendered tests with real clicks; captures at 658 and 1198. Spec decision and README.
- [ ] Report anything else that reads go or deferred directly and could not be moved.
