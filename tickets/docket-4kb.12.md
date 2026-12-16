---
id: docket-4kb.12
title: "Panes like Herdr: rounded bordered panels with a gap, not a hairline divider"
type: feature
status: closed
priority: 1
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 235 merged: the whole window is rounded panels with a gap, active side in blue; publish gate 0 on the merged tree; installed at 6044963."
---

## For you

The ticket side and the Decisions side become two panels the way Herdr draws its sidebar and content windows: each a rounded, bordered box with a gap between them, the active one with a brighter border, instead of one flat area cut by a thin vertical line.

## Why now

On 2026-12-15 you sent a picture of Herdr beside one of docket and wrote: "let us also steal the way herdr is handling its sidebar and content windows instead of" the docket divider. In the Herdr picture the sidebar and each terminal are separate rounded panels with their own border and a gap; the focused one has a lighter border. In the docket picture the two sides meet at a hairline with the tabs and the Focus tickets button crowded against it.

## Touches

The window frame around the ticket views and the Decisions side in the wide layout, the divider and how it is dragged, the border that shows which side has keyboard focus, and the opened ticket reader (which should read as its own panel: see the ticket reader redesign, docket-4kb.11). The narrow layout gets the same panel border around its single side.

## Leaves alone

What each side contains. The footer and the top bar, except where they must align with the panels.

## How to check

At 1198: two rounded panels with a visible gap; dragging the gap resizes them; the side with keyboard focus has the brighter border and it moves when focus moves; nothing inside a panel touches or crosses its border. At 658: one panel, same border. Compared side by side with Herdr, the radius, border weight, gap and focus colour match.

## Risk or cost

Every screen loses a few pixels of width to the gap and borders: the narrow-pane overflow tests must still pass. Lands before or with the ticket reader redesign so the two agree.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
