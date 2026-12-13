---
id: docket-dnc.37.12
title: "Split desk: drag the divider to resize the panes"
type: feature
status: open
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: null
close_reason: null
---

## What to build
Owner, 2026-12-13: "now that we have a split view as the default, a way to drag the divider would be nice". The divider between the ticket pane and the decision pane is fixed.

## Acceptance
- [ ] Dragging the divider resizes both panes live; the pointer shows a resize cursor over it and the hit area is wider than the drawn line
- [ ] Each pane keeps a minimum usable width; the divider stops there
- [ ] Double-click resets to the default split
- [ ] The position is remembered across restarts (window state, not a ticket or git file) as a share of the width, so it survives a window resize
- [ ] Narrow mode and Focus tickets are unchanged; returning from either restores the chosen split
- [ ] Reachable without a pointer and from the control interface; shown in `ui state`
- [ ] Graph pan and scroll in either pane are not captured by a drag that starts on the divider, and the reverse
