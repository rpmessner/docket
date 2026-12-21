---
id: docket-v2q.3
title: "Far tab: ticking timers resize the green machine header and reflow the screen"
type: bug
status: closed
priority: 2
parent: docket-v2q
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 304 after the owner's Approve; installed and relaunched on the desktop at 4f201419."
---

## For you
On another machine's tab, the green machine header stays the same size while its timers tick, so the screen no longer reflows every few seconds. Found by the owner on my_mac on 2026-12-17, looking at the desktop's docket.

Likely source on the working branch: the far notice row's elapsed labels change width as they count, for example `read {} ago` (machines/view.rs, around line 36), the connection-loss `for {}` label (around line 1009) and `{role} ended · {} ago` (machines/view/coordinators.rs). Wider text wraps or grows the row, which pushes everything below it.

## How to check
With a fake far machine at 658 and 1198 wide, capture the far tab at elapsed times that change label width (for example 9s, 10s, 59s, 1m, 10m, 1h): the header's height and the position of everything below it are identical in every capture. A window test asserts the header bounds don't change as the clock advances. Then the owner watches the desktop's docket on my_mac for a minute: nothing below the header moves.

## Visual change
Specified
> the ticking timers in the green header make the size of the header chnage over time, making the entire screen reflow
