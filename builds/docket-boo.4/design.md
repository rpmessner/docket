# Same ticket, same status

**A — Badges beside the ticket.** Keep the List’s status badge next to each ticket and use the same treatment in Graph and the open ticket.

**B — An aligned status column.** Keep ticket identity on the left, line up state and reason to its right, and use plain labels in Graph and the open ticket. Blocked, Stuck and Needs your approval keep stronger color.

**Pick A.** You can read a ticket’s status and reason without looking across the row. It also fits the existing split view without needing to reserve space for a status column. Pick B if scanning down the whole List for exceptions matters more than reading one ticket at a time. B would need an inline fallback when the pane gets narrow.

| Change | Before | A | B |
| --- | --- | --- | --- |
| `docket-boo.4/list-status` — A pairs the badge with the ticket number and inline reason. B aligns the state and the reason in separate columns. Both put the same seven words and marks in the List filter. | [List](design/before-list.png) | [List](design/a-list.png) | [List](design/b-list.png) |
| `docket-boo.4/graph-status` — The nodes, legend and counts use the same marks. A uses tinted labels and borders; B has plain labels and neutral borders. Hover the state for the reason without widening the nodes. | [Graph](design/before-graph.png) | [Graph](design/a-graph.png) · [reason](design/a-graph-reason.png) | [Graph](design/b-graph.png) · [reason](design/b-graph-reason.png) |
| `docket-boo.4/ticket-status` — An unreadable hold says **Blocked · Its hold can’t be read**, not “Held · state unknown.” A puts the reason next to the badge; B separates it from the plain status and ticket metadata with a rule. An unreadable question uses the same treatment with “Its question can’t be read.” | [Open ticket](design/before-ticket.png) | [Open ticket](design/a-ticket.png) | [Open ticket](design/b-ticket.png) |
| `docket-boo.4/lane-placement` — Both keep the temporary Board lanes. Finishing up goes to Coordinator handoff, On deck to Ready, and Stuck to Stalled. Work that needs your approval goes to Blocked, not Ready. | [Board](design/before-board.png) | [Board](design/a-board.png) | [Board](design/b-board.png) |
| `docket-boo.4/footer-count` — Both say **1 stuck**, down from **2 stalled**: the ticket in review is Finishing up, not Stuck. The footer still opens the filtered List. | [Footer on List](design/before-list.png) | [Footer on List](design/a-list.png) | [Footer on List](design/b-list.png) |

Compare `trail-3` for the review handoff, `trail-4` for the start order, `trail-6` for the only stuck build, and `trail-7` for the same blocked reason across views. Backlog is a place, not a new status. Neither option changes Timeline or moves any tabs.

## What was checked

All 14 pictures are 1600 × 1000, light theme, captured from the native window in a private Sway session with a made-up Field Guide project. Before is current main (`e4db49c3`). In both prototypes, toggling Finishing up removed and restored the review ticket, clicking the footer showed the failed build and not the review ticket, and Graph’s hover and the open ticket gave the same unreadable-hold reason.

These are fixture-driven prototypes, not the finished feature. The chosen treatment still needs live state wiring, narrow and dark checks, keyboard access to Graph reasons, and separate unreadable-question coverage. Keep any recovery guidance that the actual read error supports; don’t imply that updating fixes every unreadable record.
