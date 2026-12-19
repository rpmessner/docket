# Graph for large epics (docket-xg4.18)

## Goal
A large epic's Graph opens at a zoom where node IDs are readable, panned to what needs attention, under a toolbar that shows the full epic title.

## Why
The design critique of 2026-12-17 (F5) found docket-lqi opening at 35%, with node IDs around 6px and unreadable. The toolbar also cut the epic title to "The..." and "Split...", so nothing on screen said which epic was showing. The owner opens Graph to see what blocks what. Success: on opening, the owner can read the IDs that matter and the epic's name without zooming or hovering.

## Non-goals
- No change to the graph layout itself: node placement, edges and columns stay as they are.
- No change to node content at or above the floor. The ID-first node is docket-xg4.1's fix; the status marks belong to the status vocabulary spec (docket-xg4.16).
- No change to the split pane or its width.
- Failure even if it works: an epic that opens at the floor but panned to an empty corner, or a title that still truncates at the narrow (658 wide) window.

## Decisions
1. **Opening floor (owner).** Opening zoom never goes below a readable floor of about 65%, where IDs are at least 10px. An epic that fits at or above the floor opens fitted, as today.
2. **Open panned to attention (owner).** An epic that doesn't fit at the floor opens at the floor, panned to the nodes that need attention: Blocked or Building first, otherwise Ready, otherwise the first column. The owner pans or zooms out from there.
3. **Fit still fits everything (owner).** The Fit button fits the whole epic even below the floor, down to today's 25% minimum. Only the opening zoom is capped.
4. **Two-row toolbar (owner).** First row: "Epic map", the full epic title and the pager. Second row: the status counts and the zoom controls. The title truncates only when it is longer than the whole first row.
5. **ID only below the floor (owner).** Below the floor, after zooming out or after Fit, nodes show only their ID: no title, no labels.
6. **Pane stays as set (owner).** Large epics do not switch to full width on their own.
7. **Which nodes count (agent call).** "Attention" uses the derived ticket state from the status vocabulary spec. Until that lands, it uses the states Graph computes today. The pan centres the bounding box of the attention nodes, and if that box is larger than the view, it shows the box's top-left.

## UI states and copy
- Small epic: opens fitted, as today.
- Large epic: opens at the floor and zoom reads about "65%"; attention nodes are in view.
- Zoomed out below the floor: ID-only nodes.
- Toolbar at 658 wide: the title gets the first row beside "Epic map" and the pager.

## Acceptance checks
- A window test with a large made-up epic, at 658 and 1198 wide, opens at or above the floor with every attention node's ID box at least 10px tall and in view. Baseline: today docket-lqi opens at 35%.
- Fit on the same epic zooms to fit everything (below the floor), and nodes show ID only.
- A small epic still opens fitted.
- The full epic title shows in the toolbar at 658 wide for a title of up to 40 characters.
- From outside the code: the owner picks the pictured toolbar and opening view before they build.

## Verification plan
Unit tests on the camera for the floor, the attention pan and Fit. Window input tests through real rendering for node size, the title and ID-only nodes. Before and after captures (made-up data, 658 and 1198 wide) of a large and a small epic.

## Ask-first boundaries
- Changing the layout algorithm or the 25% to 300% zoom range.
- Remembering zoom per epic between openings.
- Any change to the pager's behaviour.

## Left to the builder
The exact floor (about 65%, set where IDs reach 10px), and how the toolbar rows split at very narrow widths. The toolbar's look comes to the owner as picture options.
