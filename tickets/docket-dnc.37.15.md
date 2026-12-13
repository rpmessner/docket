---
id: docket-dnc.37.15
title: "Back and forward through where you have been, on the mouse side buttons"
type: feature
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
close_reason: "One history for the window; mouse side buttons and Alt+Left/Right go back and forward, restoring scroll; never replays writes; gate passes."
---

Owner request 2026-12-13: 'a browser history style stack ... let the mouse forward/backward buttons navigate that stack'.

## Acceptance
- [ ] The window keeps a history of places. A place is: the repo, the ticket view (Board, List, Graph, Timeline, Backlog), the Decisions tab, the layout focus, and what is open or selected (a ticket being read, the selected epic, the selected question or pull request).
- [ ] The mouse back and forward buttons move through it; so do Alt+Left and Alt+Right.
- [ ] Going somewhere new after going back drops the forward entries, as a browser does.
- [ ] Returning to a place restores its scroll position.
- [ ] Scrolling, typing, dragging the divider, hover, and data reloads are not entries. Answering, marking Go, parking and other writes are never undone or redone by history.
- [ ] A place that no longer exists (a closed ticket filtered out, a removed question) is skipped, not an error.
- [ ] History is per window run, bounded, and not saved.
- [ ] No new visible controls unless the owner asks.
