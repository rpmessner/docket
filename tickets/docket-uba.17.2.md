---
id: docket-uba.17.2
title: "A sidebar for Needs you, projects and the Projects menu"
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
close_reason: "Merged to main in PR #724; its leftover foreman run was ended"
---

## For you
A sidebar on the left of every tab shows Needs you with its count, your projects with how many things each needs from you, and the Projects menu at the bottom.

## Why now
Projects and Needs you are in different places on each tab today, and Board hides the project list behind a button.

## Touches
- Sidebar, top to bottom: Needs you, All projects, the project list, then Projects.
- The list shows pinned projects, any project that needs you, and the one you are in.
- Projects opens upward from the bottom and keeps what it does today: filter, pin, settings, reorder.
- Under 900 wide the sidebar folds into one button at the left of the header, showing the project and the Needs you count. Clicking it opens the sidebar over the view; picking something, clicking outside or Esc closes it.
- Remove the project button and Needs you button from the header.

## Leaves alone
- What Needs you contains, how pins are saved, and what project settings hold.

## How to check
- Pick each project from the sidebar on all three tabs. The tab you are on stays.
- With nothing waiting, Needs you shows no number and still opens.
- Unpin a project that needs nothing and it leaves the list; it returns when it needs you.
- With 20 projects the list scrolls while Needs you and Projects stay put. A long project name shortens with an ellipsis.
- Narrow the window past 900 and back. No control is lost.
- Everything works by keyboard, including the shortcuts that open Projects today.

## Risk or cost
Medium. It takes about 200 pixels from the board, which is why it folds away in a narrow window.

## Visual change
Specified
> a way to unify the design of the header between board/list/graph, also redesign the epic filter and carry that through to the other tabs; make the 'need you' header w/ all the project tabs a sidebar & pu tthe projetcts menu on the bottom of that

## Details
Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.
Pictures: projects-menu.png and narrow-sidebar.png in docs/specs/window-frame. The Chat button in the first picture belongs to the bottom bar ticket.

## Notes
- 2026-12-31 user: [instruction c68a87b15e55 stop round 1 terminal t10mz] Stop: merged in #724. The owner asked for this leftover run to be stopped.
