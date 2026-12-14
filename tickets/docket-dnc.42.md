---
id: docket-dnc.42
title: "docket stalled: list Go tickets that nothing is moving"
type: feature
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "docket stalled command, Stalled group on the Go tab, count on the status line and in ui state; fixture of the 2026-12-14 state lists all seven; gate exit 0 after merging the integration branch"
---

## Why
On 2026-12-14 docket had six tickets with Go and nothing building for hours. Two causes, both invisible: docket-dnc.37.3 was open only until its integration branch reaches main, with five tickets blocked behind it; docket-dnc.38 was parked on an owner decision that was never filed. Nothing in the harness names a Go ticket that has no build, no hold and no ask.

## What to build
A read-only command (and the same list in ui state) that returns every open, non-epic ticket with Go, own or inherited, that is not accounted for. A ticket is accounted for when one of these holds:
- a live Herdr terminal carries its ticket label (docket must still work without Herdr: then this reason is simply absent)
- it has an open question, an open owner step or a hold with a reason
- an open pull request names it
- it is blocked, and the ticket blocking it is itself accounted for

Everything else is stalled. Output per ticket: id, title, and the missing reason in plain words. Exit 0 with an empty list when nothing is stalled.

## Acceptance
- [ ] Run against a fixture copy of the 2026-12-14 state, it lists docket-dnc.37.3 and docket-dnc.38 and, through them, the five blocked tickets
- [ ] A ticket with a hold, an open question or a live labelled terminal is not listed
- [ ] The window shows the count on the status line and the list on the Go tab
- [ ] Spec decision added

## Not in scope
The Stop hook that calls this lives in dotfiles. Waking a coordinator is a separate ticket.
