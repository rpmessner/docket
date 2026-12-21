---
id: docket-pos
title: "Design card: Pick buttons spill long option names; one thumbnail loses its tile"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 318."
---

## For you
In a design question card's grid, long option names fit: the Pick buttons never spill text past their edges or over each other, every thumbnail has the same rounded dark tile, and wide, short pictures stay readable.

## Why now
The owner saw it on work_mac at 22dd73b3 (relayed by mac/t28, 2026-12-17; screenshot private, kept on that Mac). A shared Before plus two options with names of about 35 characters:
1. The Pick buttons at the bottom don't wrap: the label stays on one centred line, spills out both sides, the two labels overlap and the second is cut off at the card edge. The column headings with the same names wrap correctly. Lead: the design option control in the questions design view sets normal whitespace and auto height, but the label still paints on one line; check whether the control or its inner label forces no-wrap.
2. Option A's thumbnail has square corners and a lighter background while the others are rounded and dark (maybe a hover or focus state losing the radius).
3. Wide, short pictures shrink to an unreadable strip in their tile.
The heading already names the option, so a short label (e.g. "Pick A") instead of wrapping is a real choice for the owner.

## Touches
The design question card's option grid: Pick buttons, thumbnail tiles and how pictures fit. Mockups first.

## Leaves alone
What picking does and what it records.

## How to check
Offscreen captures, made-up data, long option names (35+ characters), at 658 and 1198, light and dark, hover and focus on a thumbnail, and a wide short picture; before and after.

## Risk or cost
Small, visual only.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: [instruction 39e1db2138d8] Owner (owner-chat, 2026-12-17 13:29 local, from the Mac he is on now): "still overflowing these action buttons on the mac here". Same Pick-button spill (screenshot private, not for the repo): two long option names, both Pick labels on one line, overlapping each other and running past the card edge. Thumbnails in this capture look consistent. For the build in flight (t2h9): confirms item 1 still reproduces on the installed Mac app; no change of scope.
- 2026-12-17 user: [instruction e3c45549d38a] Owner answered docket-q-ffb55fa67e0a7e8e (2026-12-17 ~14:50 local): "Both Macs". Reinstall Docket on my_mac and work_mac from the current work branch tip (includes PR 318 Pick button fix and 305) with scripts/mac/install.sh. my_mac: this answer is the owner OK for that install only. work_mac: send it to its docket session (Mac checks) to run under the work rules. Verify on each: Info.plist DocketCommit equals the tip, the app relaunched, and a design card shows Pick A / Pick B on one line. Tell owner-chat t2hd the commit installed on each.
