---
id: docket-xg4.52
title: "All-projects footer clips the Limit for all projects button at 900 px"
type: bug
status: closed
priority: 3
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: docket-xg4.50
labels: ["design"]
created: 2026-12-24
closed: 2026-12-24
close_reason: "merged #585 as 108d3ba5dc73fde0cd3cbde7f319542f178622a2"
stage: "end"
---

## For you
In the all-projects view, the footer's "Limit for all projects" button is never cut off at the right edge.

## Why now
Found by the docket-xg4.50 design round (2026-12-23): at 900 px the all-projects footer clips the "Limit for all projects: 10" button, cutting its border at the right edge (`builds/docket-xg4.50/report.md`).

## Touches
The all-projects footer layout in `crates/docket-window`: how its right-hand controls shrink or wrap as the width falls.

## Leaves alone
The limit control's behaviour and the per-project footer.

## How to check
- At every width from 600 to 1198 px in 20 px steps, the all-projects footer's controls are fully inside the window.
- A render test asserts that the limit button's right edge is inside the window at 900 px.

## Risk or cost
Small; layout only.

## Visual change
Yes
