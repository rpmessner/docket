---
id: docket-4kb.23
title: "Graph: the epic jump menu closes as soon as it opens"
type: bug
status: closed
priority: 0
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 249 merged into the integration branch at 289473d; combined gate on the identical tree cebb351 exited 0; installed and the window relaunched; the owner still has to confirm the menu stays open in his window"
---

## For you

Clicking "2 of 6" in the Graph opens the list of epics and it stays open until you choose one, press Escape or click elsewhere.

## Why now

On 2026-12-15, after pull request 239 (docket-4kb.3) was installed, you wrote: "clicking on the dropdown in the graph view, the dropdown immediately disappears after it opens, nothing keeps it open". The tests passed because they drive the menu without the real window around it.

## Touches

`crates/docket-window/src/graph/breadcrumb/jump.rs`. A lead, not yet proven: `Jump::prepare` dismisses the menu on every redraw unless the jump button holds keyboard focus. In the real window something takes focus back straight after the click (the Graph prepares its own keyboard focus when drawn, and it redraws constantly while edge dots are moving), so the next frame closes the menu.

## Leaves alone

The rest of the Graph control row and the zoom buttons.

## How to check

First reproduce it the way you hit it: a window-level test with a real mouse press and release on the button, an epic with a Building ticket so the edge dots animate, and several frames advanced afterwards; the test must fail on the current tip showing the menu gone. Then fix, and the same test shows the menu still open after many frames, an item click lands on that epic, and Escape and a click outside close it. Check the other new menus for the same fault (right-click menus from pull request 240, the footer limit menu in 245, the Approval menu in the ticket reader).

## Risk or cost

Small. The fix must not leave the menu open when you switch tab or project.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
