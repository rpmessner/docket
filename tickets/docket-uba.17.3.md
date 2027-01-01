---
id: docket-uba.17.3
title: "One epic menu that carries across the tabs"
type: feature
status: closed
priority: 2
parent: docket-uba.17
blocked_by: ["docket-uba.17.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-31
close_reason: "Merged to main in PR #723; its leftover foreman run was stopped"
---

## For you
One epic menu next to the tabs filters Board, List and Graph, and your pick stays when you switch tabs.

## Why now
Board has a plain list of epic names, Graph has a different status menu and arrows, and List has neither.

## Touches
- A menu button beside the tabs reading All epics or the picked epic's name, with a clear button once one is picked.
- The menu: a search box, All epics, then each open epic with its progress (15 of 18), a bar, and one line such as 2 in progress. Finished epics sit behind one line at the bottom.
- Board, List and Graph show only that epic's tickets.
- On Graph it replaces the Epic status menu and the 1 of 6 arrows.

## Leaves alone
- How tickets belong to epics, and the graph redesign in docket-uba.9.

## How to check
- Pick an epic on Board, then open List and Graph. Both show only its tickets.
- Clearing it brings everything back on all three. Changing project clears it.
- Search finds an epic by part of its name. No match says No epics match. A project with no epics says No epics yet.
- If the picked epic finishes while picked, it stays picked and its tickets still show.
- In All projects, two epics with the same name can be told apart by project.
- Up, Down, Enter and Esc work in the menu.

## Risk or cost
Small to medium. If docket-uba.9 lands first, the Graph controls to remove may already be gone.

## Visual change
Specified
> a way to unify the design of the header between board/list/graph, also redesign the epic filter and carry that through to the other tabs; make the 'need you' header w/ all the project tabs a sidebar & pu tthe projetcts menu on the bottom of that

## Details
Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.
Picture: board-epic-menu.png in docs/specs/window-frame.

## Notes
- 2026-12-31 user: [instruction 4d26f60d4232 stop round 1 terminal t10my] Stop: merged in #723. The owner asked for this leftover run to be stopped.
