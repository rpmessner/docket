---
id: docket-clt
title: "Graph view: the arrow buttons page only through epics in the same category"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Graph Previous and Next walk only the current epic category in map order and stop at the ends; model and rendered tests; gate 0."
---

## For you
In the Graph view, the arrow buttons step only through epics in the same category as the one you are looking at (for example Active), in the order the map shows them, and stop at the ends of that category.

## Why now
You asked for it on 2026-12-14: today the arrows walk every epic, so paging from an Active epic lands in Finished ones you were not looking for.

## Touches
- Previous and Next in the Graph view, by button and by key: the list they walk is the current epic's category, within the current project scope and filters
- At the first or last epic of a category the arrow is unavailable, in the existing disabled style
- An epic that changes category while open (it finishes) keeps showing; the arrows then walk its new category

## Leaves alone
- The epic map and its tiles, which still reach every category
- Back and Forward history
- How categories are decided

## How to check
Open an Active epic from the map and press Next until it stops: you only saw Active epics, in map order. Do the same from a Finished one. A test walks each category and asserts no epic from another category appears.

## Risk or cost
With one epic in a category both arrows are unavailable, which is correct but may look inert; the map is the way to another category.

## Visual change
No

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: Owner, 2026-12-14: 'we shouldn't show closed epics when i'm viewing an active one when I hit the arrow'.
