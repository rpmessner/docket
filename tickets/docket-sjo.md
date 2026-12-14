---
id: docket-sjo
title: "A ticket can be blocked by a ticket in another repo"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "A ticket can be blocked by a ticket in another configured repo; unknown or unreachable always blocks; check, readiness, notices and the window respect it; tests and gate pass."
---

Owner, 2026-12-13: 'I am not sure if we are able to add blockers cross-project, but that should definitely be a thing.' Today `docket dep add <id> <blocker>` takes ids in one repo; only a hold can wait on a ticket in another configured repo, and a hold is a coordinator's temporary record, not part of the plan.

## Acceptance
- [ ] Reproduce: dep add with a blocker id from another configured repo; record what happens today.
- [ ] A dependency may name a ticket in another configured repo (ids are already prefixed per repo; decide whether the prefix alone resolves the repo or the record names it, and what happens when two repos share a prefix).
- [ ] Readiness: a ticket with an open foreign blocker is blocked; it becomes ready when the blocker closes, and the ready notice fires then (through the settled-read rule).
- [ ] Missing or unreadable foreign repo, or an id that does not exist there: the ticket stays blocked and check reports it clearly; never treated as closed.
- [ ] check validates foreign references; cycles across repos are detected.
- [ ] The Go tab, the tree and show name the foreign blocker with its repo; the window opens it.
- [ ] A repo that is not in config on another machine: the file still parses and check says what is unresolved.
- [ ] Spec decision and README; state the rule as a table (blocker state x reachable -> blocked or ready).
