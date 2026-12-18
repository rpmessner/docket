---
id: docket-nm3
title: "macOS: Cmd-Q and other common shortcuts do nothing"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 339."
---

## For you
On the Mac, Cmd-Q does not quit docket; the owner reports common keyboard shortcuts in general do not respond. Cmd-Q, Cmd-W, Cmd-A/C/X/V and Cmd-[ / Cmd-] are bound in docket-platform desktop/shortcuts.rs and handled in view.rs window_key (at 89ad014c), so the keystroke is not reaching that handler on macOS. Unconfirmed lead: macOS delivers Command shortcuts through the app menu (key equivalents), and docket may not register an app menu or gpui actions. Reproduce on a Mac first and list which shortcuts work and which do not, then fix at the cause. Also check Cmd-H (hide) and Cmd-M (minimise), the standard app-menu shortcuts.

## How to check
On the Mac, with the docket window focused: Cmd-Q quits, Cmd-W closes the window, Cmd-H hides, Cmd-M minimises, and Cmd-A/C/X/V work in text fields. Linux Ctrl shortcuts unchanged. Mac checks run through the work_mac docket session at the exact head.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: work_mac check docket-nm3-check at 6c2a96af (merged as 339): scripts/mac/check.sh PASS (5 steps) and --full PASS (8 steps, no failing tests). Manual Cmd-Q/W/H/M steps pending the owner's OK on the Mac to build and drive a disposable Docket.app.
