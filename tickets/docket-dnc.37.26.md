---
id: docket-dnc.37.26
title: "All projects applies to the decision pane only: the Board and other ticket views ignore it"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: ["docket-dnc.37.25"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "All projects changes both panes: Board, List, Timeline and Backlog grouped by project, Graph as grouped epic tiles; ticket actions act in the ticket own repo; one project restores its saved view; rendered and write tests at 658 and 1198; gate exits 0 on dc7dd18 plus the branch"
---

## Why
Owner, 2026-12-14: "the All projects tab only seems to apply to the right pane, not the board, this is very confusing". Choosing All projects in the picker (docket-dnc.37.5) widens Questions, steps, pull requests and Go to every project, while the ticket views on the left keep showing one repo, with nothing saying which.

## What to decide and build
Either the ticket views follow the choice (a Board, List, Graph and Timeline across all projects, grouped by project), or the window makes the split explicit: the left pane names the project it shows and has its own way to change it, and All projects is worded as a decisions scope. Ask the owner which; recommendation: the ticket views follow, grouped by project, because one control changing half the window is the confusing part.

## Acceptance
- [ ] After choosing All projects, both panes show the same scope, or each pane states its own scope in words
- [ ] Rendered tests at 658 and 1198 with three projects
- [ ] Spec decision 44 updated

## Notes
- 2026-12-14 user: Owner decision 2026-12-14 (docket-q-1c15d65e5d64f316): both panes follow. With All projects chosen, Board, List, Graph and Timeline show every project, grouped by project.
