---
id: docket-dnc.37.3
title: "Split desk: a docked Questions pane beside the ticket views"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: ["docket-dnc.37.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-14
close_reason: "Built and live: the split desk (ticket views beside the decision pane, Focus tickets, narrow Tickets and Decisions toggle, grouped navigation) is on the integration branch and in the installed window; five later tickets were built on it and closed. Pull request 67 carries the whole integration branch to main and stays the owner to merge."
---

## What to build
Slice 2 of concept B. Ticket views (Board, List, Graph, Timeline) on the left, a decision pane on the right showing Questions, each with its own scrolling and navigation.

## Acceptance
- [ ] Questions are visible and answerable beside any ticket view
- [ ] A Focus tickets control hides the decision pane to give a ticket view the full width, and brings it back
- [ ] Below a set window width the window shows one pane with a persistent Tickets / Decisions toggle that remembers each pane's position
- [ ] Pane selection and action buttons are visually distinct (the mock-up's critique: same fill)
- [ ] Navigation is grouped: ticket views together, decision views together
