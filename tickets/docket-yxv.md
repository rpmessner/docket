---
id: docket-yxv
title: "Graph: spread the lines leaving a ticket and crossing a row"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #610: Graph lines leaving a ticket and crossing a row each get their own height"
stage: "end"
---

## For you
In the Graph, you can follow each line from the ticket it leaves. Lines leaving one ticket start at their own heights, and lines crossing the same row no longer sit on top of each other.

## Why now
All horizontal lines run through the middle of a row, so everything leaving a ticket starts as one line. In the build slots epic, eight lines leave docket-nwi.11 as one, and overlapping dashes look like a solid line.

## Touches
- Where lines leave tickets, and the height at which they cross a row
- If you pick B, also where lines enter tickets, and the size of the arrowheads

## Leaves alone
- Where the tickets sit
- Line colors, dashes for closed blockers, highlighting and the moving dot
- Zoom, pan and Fit

## How to check
Open Graph on the build slots epic (docket-nwi) and look at docket-nwi.11: you can count the lines leaving it and follow each one. Then check a small epic, where a single line still runs straight.

## Risk or cost
Very busy tickets have less room between lines, and small zoom levels bring lines close together. Graphs may get slightly wider or narrower.

## Visual change
Yes

## Details
Mockups drawn from the real docket-nwi and docket-n0r graphs, in this ticket's evidence folder:
- A: lines spread where they leave and cross; lines into one ticket still join into one arrow. Recommended.
- B: every line also gets its own way in and its own arrow.

Today: `crates/docket-core/src/graph/layout.rs` (`tracks`) gives each target ticket one vertical lane per gap, and `crates/docket-window/src/graph/diagram.rs` puts every horizontal run at the row's center.

- [ ] No two lines share any stretch, except lines joining into the same ticket under A
- [ ] The joined stretch under A is drawn once, so dashes stay dashes (the mockup still shows it solid)
- [ ] Lines leaving one ticket never cross each other on the way out
- [ ] A ticket with one line out keeps it in the middle; a line between tickets on the same row stays straight
- [ ] Lines stay clear of every card and stay apart at the zoom levels the current clearance test covers, or merge on purpose below a readable zoom
- [ ] The drawing is the same every time for the same tickets
- [ ] Checked on docket-nwi (63 tickets) and docket-n0r (10), wide and narrow, light and dark

## Notes
- 2026-12-25 user: [instruction c7e0c606e526] Mockups for docket-yxv are ready, so no design round is needed. Publish builds/docket-yxv/evidence/today.png, option-a.png and option-b.png (they show only docket ticket titles) to pr-assets, then file the design question: before today.png; options "A: lines spread, arrivals join" (option-a.png, recommended), "B: every line on its own" (option-b.png) and "Neither". Label them as mockups. Build only after the owner picks. The throwaway drawing script is ~/.cache/owner-chat/graph-lines/draw.py, for the ordering rule only.
- 2026-12-25 user: [instruction c7e0c606e526 acting] publishing today.png, option-a.png, option-b.png and filing the design question
- 2026-12-25 user: Owner in chat, 2026-12-25, after seeing A and B: "option b". Build option B: every line on its own, including its own way in and its own small arrow (option-b.png). The acceptance lines about a joined stretch under A no longer apply.
- 2026-12-25 user: [instruction c98fb8031b9d] The owner picked option B in chat ("option b", noted on docket-yxv). This replaces the recommendation in c7e0c606e526: on the design question recommend "B: every line on its own" and say in the ask that it confirms his chat pick. The build still needs his pick on that question (design_approved: true). If the question is already filed, leave it as it is.
- 2026-12-25 user: [instruction c98fb8031b9d acting] question not yet filed; recommending B on it
- 2026-12-25 user: [instruction c7e0c606e526 done] today.png, option-a.png, option-b.png on pr-assets 3dc7a2aa; design question docket-q-0b610fb5d632ec0c filed, labelled mockups
- 2026-12-25 user: [instruction c98fb8031b9d done] docket-q-0b610fb5d632ec0c recommends B and its ask says it confirms the chat pick
