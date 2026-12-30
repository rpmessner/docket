---
id: docket-uba.2
title: "One kanban board replaces Home, Triage and Backlog"
type: feature
status: closed
priority: 2
parent: docket-uba
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #695 (9c60daf4)"
---

## For you
One kanban board replaces Home, Triage and the Backlog tab. Every ticket is one card in one column, and moving a card, by dragging or by keyboard, is how its state changes.

## Why now
Step 2 of docs/specs/flow.md, accepted by the owner in docket-q-0e0e562ab463831b. On 2026-12-29 the owner made the board the centre of epic docket-uba (instruction 6ab648606570): it comes right after docket-uba.1, as soon as the saved column can be read.

## Touches
- Home, Triage and the Backlog tab become one board page; List and Graph show the same columns
- Moving a card sets its column, with no separate approval, pause or First control
- The Review desk opens over the board instead of beside it

## Leaves alone
- The build start path and close-out (docket-uba.3 and docket-uba.4)
- Other-machine tabs, which are being removed (docket-tec)
- Who may move a card from Backlog to Ready: one rule, easy to change; until the owner answers, only the owner

## How to check
At 972 x 595 every active column sits side by side, Backlog and Done fold to strips that open on a click, the page does not scroll (only a long column does), and the Review desk opens over the board. Moving a card by drag or keyboard changes its column, and the change shows in List, Graph and `docket show`.

## Risk or cost
Large. It replaces this week's Home lanes, Triage and Backlog screens.

## Visual change
Specified
> let's merge the 'triage' and 'home' pages into one kanban board taht behaves like one and everything else flows downstream from that
> it never shows columns unless the window is way wider than I usually have it
> still far too much scrolling

## Details
Layout: the full-width board from ~/.cache/owner-chat/board-mockups/index.html?v=A (shots/a-small.png and a-mid.png). The pull request shows the result at 972 x 595. Bring in docket-boo.11's work (Tests running on Finishing up cards, branch feat/docket-boo.11-tests-running, PR #690) as the board's card status.

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
- 2026-12-29 user: Owner in chat, 2026-12-29: "i hate the new home screen, it never shows columns unless the window is way wider than I usually have it, which makes it hard to use, also there's still far too much scrolling". Measured the same day: their docket window is 972 x 595, sometimes 1642 x 685. Home shows columns from 870 px and gives Blocked its own from 1320, but with the Review desk open at 972 the board has under 600. So the design must work at 972 x 595 first: every column side by side, the page never scrolls, only a long column does. Mockup drawn by owner-chat with real tickets: ~/.cache/owner-chat/board-mockups/index.html, pictures in shots/. A (recommended): the board takes the full width, Backlog and Done are folded to strips that open on a click, and the Review desk opens over the board from a "needs you" button. B keeps the desk beside the board and hides Blocked at 972. Not picked yet; other-machine tabs are being removed (docket-tec), so leave them out.
- 2026-12-29 user: Coordinator t109m, 2026-12-29: dependency on docket-uba.1 removed per owner instruction 6ab648606570; the build starts from docket-uba.1's branch at a4ba147e, where Ticket::column() can be read.
