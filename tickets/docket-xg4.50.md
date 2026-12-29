---
id: docket-xg4.50
title: "Footer shows an empty outlined pill at the left"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: ["docket-xg4.42"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-23
closed: 2026-12-24
close_reason: "Fixed by the reinstall: the owner checked the reinstalled Docket on the Mac (step docket-s-a9d4b16a93ca8e1b) and the empty pill is gone; current code showed none in about 70 footer states. Two other footer defects from the round filed as docket-xg4.51 and docket-xg4.52."
stage: "end"
---

## For you
The footer never shows an empty outlined pill. The control there shows its words, or is not drawn.

## Why now
Seen in the owner's screenshot from work_mac, 2026-12-23, at the left of the footer beside "Check-ins: 0 enrolled": an outlined pill about 40 px wide and 8 px tall with nothing in it.

## Touches
The left group of the window footer (`footer` and `local_footer` in `crates/docket-window/src/view.rs`, `connection_controls` in `connection.rs`). Which control it is, and why it collapsed, is not known yet: reproduce it first. It may be a footer button squeezed flat, or one drawn with no label.

## Leaves alone
What the footer controls do, and the one-row layout from docket-xg4.42.

## How to check
Reproduce it in a window test, then show that every footer control either has its full height and a label or is absent, across the supported widths and coordinator states. Captures with made-up data.

## Risk or cost
Low once reproduced. Finding the state that causes it may take longer than the fix. It is not known whether that Mac window already had docket-xg4.42.

## Visual change
Yes

## Details
The owner's screenshot is not attached because it shows work project names.

## Notes
- 2026-12-23 user: 2026-12-23 design round (Claude Code, t7r7): the empty pill did not reproduce on current code across about 70 footer states (widths 240-1198, repo/epic/all-projects scope, coordinator Start/Focus, stalled 0/1, updater states). Owner step docket-s-a9d4b16a93ca8e1b asks whether it still shows on the reinstalled Mac. Two other footer defects found, to file if confirmed: (1) at 600-620 px the epic coordinator button ellipsizes the epic name to almost nothing ('Focus  Atl...  coordinator', with doubled spaces); (2) all-projects footer at 900 px clips the 'Limit for all projects: 10' button at the right edge. Pictures: builds/docket-xg4.50/ report (unpinned).
