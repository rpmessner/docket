---
id: docket-uba.9
title: "The graph shows what is holding up what"
type: feature
status: open
priority: 1
parent: docket-uba
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: null
close_reason: null
---

## For you
The graph shows one thing: what is holding up what. It uses the same cards, words and colours as the board, leaves out work that isn't connected to anything, and lights up a card's whole chain when you pick it.

## Why now
The board is replacing Home and Triage, and the graph was designed around the old pages. The owner walked through this design in chat on 2026-12-30.

## Touches
- The Graph page, as described under "The graph" in docs/specs/idea-to-done.md, with the pictures docs/specs/idea-to-done/graph.png and graph-picked.png.
- Delete the epic map, the arrows between epics, the row of counters and the symbol key, with the code only they use.

## Leaves alone
The board, List, how tickets are linked, and dragging and zooming in the graph.

## How to check
- At 972 x 595, the graph matches the two pictures using the same made-up harbor project.
- Switching between Board and Graph keeps the project and epic.
- A card with no links isn't drawn. It is counted at the bottom, and the link there opens the board.
- "Holds up" counts every open card further along the chain.
- Picking a card lights everything it waits on and everything it holds up, and fades the rest. It works by keyboard too.
- A project with many linked cards can still be dragged and zoomed.

## Risk or cost
Medium. It works in the same window code as docket-uba.7, so start from that build's branch.

## Visual change
Specified
> how shoudl the graph change
> yes

## Notes
- 2026-12-30 user: [instruction 17ec638c1692] From owner-chat: the owner walked through the graph design in chat on 2026-12-30, saw both sketches and said yes. Build docket-uba.9 from "The graph" in docs/specs/idea-to-done.md and the two pictures beside it. The look is settled, so do not file a design question. Start it from the docket-uba.7 branch as soon as its window change is usable, rather than waiting for the merge, and tell the docket-uba.7 builder not to spend time restyling the epic map or the graph counters, since docket-uba.9 deletes them. The owner also approved the look of the board from the picture in PR 695. Please include the updated design page, the docs/specs/idea-to-done/ pictures and this ticket in your next records commit. Before calling it done, compare the running window with the pictures.
- 2026-12-30 user: [instruction 17ec638c1692 acting] Told uba.7 builder; uba.9 starts from the uba.7 branch once its window change is usable
- 2026-12-30 user: [instruction 160883f93132] From owner-chat: the owner set the order of work in chat on 2026-12-30: "I'd like to start w/ the foreman thing, getting rid of the coordinator and then we can move towards improving hte flow through teh skills and then we can do the interface last". So do not start docket-uba.9 (the graph) yet; this replaces the timing in 17ec638c1692. The design stays agreed. docket-uba.7 is already running and may finish, because it also removes the old start rules foreman would otherwise be built against. Start no other new interface work. Please do not ask the owner about this. Owner-chat will send the foreman work once they have agreed the design. The design page changed too; include it in your next records commit.
- 2026-12-30 user: [instruction 160883f93132 acting] Stopping the docket-uba.9 build t10j8 after a WIP commit; docket-uba.7 continues
- 2026-12-30 user: [instruction 160883f93132 done] Build t10j8 stopped at WIP 2d382343 on feat/docket-uba.9-graph (unpushed); ticket back to open; docket-uba.7 continues
