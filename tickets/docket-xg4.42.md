---
id: docket-xg4.42
title: "Footer cuts off the Builds button below about 693 px wide"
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
close_reason: "merged #549 as 36114c00305f80f123cfae87475445c25517ec12"
stage: "end"
---

## For you
At narrow widths every footer control stays whole and readable; nothing is cut off at the right edge.

## Why now
docket-xg4.37.2's build on 2026-12-20 swept widths in a native fixture with a coordinator row: the Builds button's right border disappears below 693 px at 40833877, and at 658 px 'Builds: 1' shows but its chevron and right border are cut. With xg4.37.2's approved stalled chip (12 px wider), clipping starts below 705 px and at 658 the label is cut after 'Builds'. The approved pictures came from a model without the No coordinator / Start coordinator controls, so they didn't show it. Crops: builds/docket-xg4.37.2/evidence/local-footer/.

## Touches
How the footer fits its controls at narrow widths (which ones shorten, wrap or move).

## Leaves alone
What each control does, and the wide layout.

## How to check
Width sweep from 1198 down to the window's minimum, with and without a coordinator row and the stalled chip: no control is cut at any width, at dark and light.

## Risk or cost
Small to medium; the owner picks the narrow layout from captures.

## Visual change
Yes

## Notes
- 2026-12-20 user: 2026-12-20 coordinator: also in scope for the after-pick build: in the epic-focused footer at 658 px, the stalled chip covers the Focus button (seen in xg4.37.1's captures at 40833877 and 171e6d37). Check that footer variant in the width sweep too.
- 2026-12-20 user: 2026-12-20 coordinator: c9s.2's pick is Popover (docket-q-e019dddfbcc852bd), so the footer won't get a Resume button; xg4.42's worst case is narrower than pictured.
