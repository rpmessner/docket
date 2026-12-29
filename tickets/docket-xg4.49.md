---
id: docket-xg4.49
title: "Withdrawn question title wraps one letter per line in a narrow side panel"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: ["docket-xg4.27"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #577 as 89368c7765a66ed634f312904e5f16877807cf04"
stage: "end"
---

## For you
A withdrawn question in the Answered history reads normally in a narrow side panel, like the answered rows around it, instead of one letter per line.

## Why now
Seen by the owner on work_mac, 2026-12-23. In a side panel about 290 px wide, a withdrawn question's title wrapped to one or two letters per line and filled the rest of the panel.

## Touches
The withdrawn row in Answered (`withdrawn_row` in `crates/docket-window/src/answered/withdrawn.rs`). The title shares one line with the ticket ID, the Withdrawn pill, the date and the chevron. Those never shrink (`flex_none`), so the title gets only what is left. In a narrow panel, use the layout of the answered rows beside it: title on the first line, cut with an ellipsis, and the facts below it.

## Leaves alone
The wide layout approved in docket-xg4.27, the expanded detail, and answered rows.

## How to check
A window test with a withdrawn question with a long title at the narrowest side panel width: the title keeps a readable width and the row is no taller than its two lines. The existing wide-layout tests still pass. Captures at narrow and wide widths, dark and light, with made-up data.

## Risk or cost
Low: layout of one row.

## Visual change
Yes

## Details
Not Mac-specific from the code. docket-xg4.27 built the row. The owner's screenshot is not attached because it shows work project names.
