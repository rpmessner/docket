---
id: docket-phy
title: "Narrow window: the first ticket starts 40% down; repeated heading, empty lanes and three coordinator controls take the room"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-akf"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "First card starts in the top third at 658 (y 275 to 225); lanes empty across the board take no column; the coordinator is one footer line with one action per scope, table in spec decision 43; gate exits 0. Open: an ended global coordinator is only announced under All projects (flagged for the owner on the pull request); stacked on pull requests 145, 156, 158."
---

## Why
Critique points 7 and 8. At 658 px the first card starts about 40% down the window: top bar, Tickets/Decisions, Board/List/Graph, a "Board" heading that repeats the selected tab, then a lane legend. Empty lanes render as a dash, so cards stack in one narrow column with most of the pane blank. The coordinator appears in up to three places with three start buttons at once (top bar "Global coordinator ended [Resume] [Start a new one]", footer "No coordinator is running for <project>. [Start coordinator]").

## What
Remove the heading that repeats the tab; collapse empty lanes; one coordinator status line in one place with one button.

## Acceptance
- [ ] At 658 px the first card is in the top third
- [ ] An empty lane takes no column
- [ ] The coordinator is stated once, with one action
- [ ] Before and after captures at 658 and 1198

Source: the outside design critique of 2026-12-14 (a subagent playing a blunt product designer, read-only, from the spec, README, window code and about 20 captures of made-up data). Each claim below was "seen in a capture" or "read in code" by the reviewer; re-check it against the current window before building, since several pull requests have merged since.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
