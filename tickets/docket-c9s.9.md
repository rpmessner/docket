---
id: docket-c9s.9
title: "Board and Graph: Tab can't reach a card's build shortcut"
type: bug
status: closed
priority: 2
parent: docket-c9s
blocked_by: ["docket-c9s.4"]
related: []
supersedes: []
discovered_from: docket-c9s.4
labels: ["design"]
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #566 as ce473358130474da23f96bb27e6c5c201f9660b7"
stage: "end"
---

## For you
On the Board and Graph, the keyboard can't reach a card's Open build shortcut ("Runs on <machine>"): Tab stops on the ticket card, and Shift+Tab on the Graph returns to the window chrome instead of the shortcut. Only a pointer can use it today.

## Why now
2026-12-22, from docket-c9s.4's build: the picked design calls for keyboard focus with a visible ring. Native Sway found that the Board/Graph ticket pane has no general Tab handling (the footer and other panes do). One scoped attempt with a pane-only tab group failed: on the Graph, Shift+Tab then Tab landed on FocusId 28, not the shortcut (20). It was reverted, and c9s.4 shipped pointer-only.

## Touches
Focus order in the Board and Graph ticket panes (the kit's tab handling, kit::tab_key) and the card's shortcut.

## Leaves alone
Other panes' tab order; global key bindings; what the shortcut does.

## How to check
- In native Sway, Tab and Shift+Tab reach the card's shortcut on both the Board and the Graph, with a visible focus ring, and come back to it.
- Enter opens the build.
- A test pins the order.
- Nothing else in those panes is skipped or trapped.

## Risk or cost
Medium: focus order in a shared kit.

## Visual change
Yes

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: not started on its design-round grant: it fixes reach to the shortcut docket-c9s.4 adds (not on main yet), and the focus ring is already in c9s.4's picked pictures. Blocked on docket-c9s.4. When it's ready, brief the design round to capture the ring against c9s.4's pick, not new options.
- 2026-12-23 user: 2026-12-23 coordinator t5cg, from the design round: (1) Board already reaches the shortcut by Tab and Shift+Tab; on the Board the change is the focus tooltip, which wraps into a one-letter column. (2) Graph: focusing the batch button hides the build shortcuts, so a forward Tab skips them; Shift+Tab can still reach them. (3) For the real build: one physical Enter on the focused shortcut makes two identical agent.focus calls on Board and Graph, also on main. Pin exactly one call per Enter and remove the duplicate activation path.
