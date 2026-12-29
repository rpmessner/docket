---
id: docket-t9p
title: "Graph: a card's 'blocks N' label is cut to 'locks N'"
type: bug
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-yxv
labels: ["design"]
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #611: Graph card shows 'unblocks N' whole on the title line"
stage: "end"
---

## For you
In the Graph, a blocked ticket's card shows its "blocks N" label in full instead of cut to "locks N" under the ticket ID.

## Why now
Seen in docket-yxv's captures (before and after, so already on main): on the docket-n0r graph at 1600 px, the docket-n0r.3 card reads "locks 2" and docket-n0r.5 reads "locks 4", the label's first letter hidden behind the ticket ID.

## Touches
- The card header in the Graph: ticket ID, "blocks N" and the status word

## Leaves alone
- Line routing (docket-yxv)
- Card size and positions

## How to check
Open the Graph on docket-n0r at a wide and a narrow window, light and dark: every "blocks N" label is whole and none overlaps the ticket ID or the status word; if the header can't fit, the title side shortens, not the label's first letters.

## Risk or cost
Card headers are tight; showing the label whole may shorten the visible ID or need a smaller label.

## Visual change
Yes

## Details
Evidence: `builds/docket-yxv/evidence/before-n0r-wide-light.png` (pr-assets once docket-yxv publishes). Card header code is in `crates/docket-window/src/graph/`.

## Notes
- 2026-12-25 docket: Backlog: Created without an approved epic
