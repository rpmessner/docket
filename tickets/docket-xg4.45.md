---
id: docket-xg4.45
title: "Change list range label counts a row that only shows its gutter"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-23
close_reason: "merged #545 as 403d9d47b77a86654f26017fbcc9de0bacee48ab"
stage: "end"
---

## For you
In the pull request Change list at narrow width, the range label can read "Showing 7–10" when only rows 8–10 are on screen, because the bottom gutter of row 7 is still in view. The label should count only rows you can actually see.

## How to check
At 658 px, scroll the Change list of a 10-change PR to the end: the label reads "Showing 8–10". A window test pins that a padding-only intersection doesn't count.

## Visual change
Yes

> Specified: the label's wording stays the same; only the numbers change to match the visible rows.

## Notes
