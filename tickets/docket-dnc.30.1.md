---
id: docket-dnc.30.1
title: "Go mark: tickets Ryan has approved to build without asking again"
type: task
status: closed
priority: 2
parent: docket-dnc.30
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 48; Ryan accepted it as built in question docket-q-f7294072d417bff0 (marker clear, an epic covers its children)."
---

## What to build
A per-ticket go mark Ryan sets and clears from the window (ticket drawer and board card) and the command line. `docket ready --go` lists tickets that are both unblocked and marked. Agents cannot set it.

## Acceptance
- [ ] `docket go ID` / `--clear` and a control in the drawer; the mark is visible on board cards and Timeline rows
- [ ] `docket ready --go --json` lists only unblocked, marked, unclaimed tickets, in priority order
- [ ] The mark is recorded with who and when, in the ticket file; an agent session setting it is refused or flagged (say how identity is decided)
- [ ] Ryan marks a ticket in the window and sees it in `docket ready --go`
