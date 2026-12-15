---
id: docket-b1a
title: "An epic whose children are all closed stays open and nothing says so"
type: bug
status: closed
priority: 2
parent: docket-akf
blocked_by: []
related: ["docket-fow"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "An open epic whose descendants are all closed shows as Finished with an owner Close epic action (confirm, Undo) on Board, Graph and Go; check warns; closing the last child says so; the Board bar fills by the done fraction; gate exits 0 on the integration tip. Open: owner trial; two tile oddities noted in the pull request."
---

## What happens
Owner, 2026-12-14: "is docket-dnc.37 building? ... why does it not show as complete then? do we have a gap in process that allowed this to happen?" The Navigation epic had Go, was open, and all 28 children were closed. The window showed it as approved work with nothing building. Nothing flagged it: check was clean, stalled and the Go queue do not list epics, the dispatch go-state script reported an empty board, and the close-out routine in docs/coordinator.md has no step for the parent.

## What to build
- The check command warns in the main checkout: "epic X: all N children are closed; close it or add work".
- The window shows such an epic as Finished, waiting to be closed, with its children count and one owner action to finish it; never as Ready or idle Go. Board, Graph and Go tab agree.
- Closing a ticket says so when it was the last open child of an epic.
- docs/coordinator.md close-out: after closing a ticket, if its parent has no open children, the coordinator proposes finishing the epic to the owner in the same turn (README update per the house rule), or files the remaining work.

## Acceptance
- [ ] check warning tested; none for an epic with no children at all (a new epic)
- [ ] Rendered test: finished epic in Board, Graph and Go tab
- [ ] close output tested
- [ ] coordinator.md updated

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
