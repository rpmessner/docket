---
id: docket-1ph.14
title: "Backlog tab groups tickets under their epics, so a whole epic comes back in one action"
type: feature
status: closed
priority: 2
parent: docket-1ph
blocked_by: ["docket-ys4"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-22
closed: 2026-12-24
close_reason: "merged #593 as 975e1fbb283cbdecf13988861efa233ac91fa1ac"
stage: "end"
---

## For you
The Backlog tab lists its tickets under their epics. Each epic is one heading you can bring back (or leave) as a unit, with its tickets folded beneath it, instead of a flat list where every ticket has to be pulled out on its own. Tickets with no epic sit in their own group.

## Why now
Owner, 2026-12-22: "the backlog tab should organize by epic, right now you'd have to pull tickets out individually". Same day as docket-ys4 (park a whole epic from the window), whose bring-back from the Backlog tab needs somewhere to sit.

## Touches
The Backlog tab list in `crates/docket-window/src/backlog.rs` (the group loop around line 777 splits rows only into "New, not decided" and "Kept in Backlog"): group rows by parent epic within those sections, an epic heading with its count, collapse/expand, and an epic-level bring-back that restores the epic's approval for the children that inherit it. A child whose epic is not itself in Backlog still shows under that epic's heading, with ticket-level controls only.

## Leaves alone
What parking and bring-back do to tickets on disk (docket-ys4 owns the epic cascade and its rules); ticket-level Move to Backlog and Approve; the Board, List, Graph and Timeline.

## How to check
A design round first, at 1198 dark and 658 light, with a realistic Backlog (two epics with several children each, one epic partly approved, some unparented tickets, new and kept sections): headings, counts, folding, and where the epic bring-back sits. The owner picks before anything is built. Then: bring back a whole epic from its heading in one action with Undo; its inheriting children leave Backlog together; unparented tickets behave as today.

## Risk or cost
Medium. Must agree with docket-ys4's design for epic bring-back so the two don't ship two different epic controls; build after or alongside it.

## Visual change
Yes

## Details
Related: docket-ys4 (in review), whose "How to check" already names "the epic in the Backlog tab with its bring-back". This ticket is the Backlog tab's organization as a whole; ys4 is the park action and the cascade.

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: owner picked Epics first (docket-q-d350ca2acf769d9d). Blocked on docket-ys4 (its Bring back epic card is the epic heading here); the real build starts after ys4 merges. Build fills carry the round's critique: one status badge per row, date once, no repeated cascade line; add the row-render check the round proposed.
