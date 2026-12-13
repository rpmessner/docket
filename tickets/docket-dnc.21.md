---
id: docket-dnc.21
title: "Graph: a click that moves a few pixels is treated as a pan"
type: bug
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #32: a press that moves up to 4 px is a click; tested through GPUI dispatch"
---

## What happens
Found in Ryan's logged session, 2026-12-13: three drags of 1 to 4 px between card clicks on the graph. Each was meant as a click; the card did not select. Ryan confirmed some clicks seemed to do nothing.

## What to build
A dead zone in the gesture machine: pointer movement under a stated threshold (about 4 logical px) between press and release is a click, not a pan.

## Acceptance
- [ ] Test through GPUI dispatch: press, move 3 px, release on a card selects it and logs a click, no drag_end
- [ ] A drag past the threshold still pans from the press point without a jump
