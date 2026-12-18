---
id: docket-a56
title: "Stale focus disables every shell key until something refocuses"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-nm3
labels: []
created: 2026-12-17
closed: 2026-12-18
close_reason: "Merged as pull request 355."
---

## For you
After some clicks (for example a project's 'needs you' badge), focus stays on an element that is no longer drawn. GPUI then dispatches keys only to the window root, so every shell key handler is dead until something takes focus: / search, Escape, copying selected text, history keys (Alt-arrows, Cmd-[ / Cmd-]), Tab. Found by docket-nm3's build, reproduced on Linux at base 7c5c9450. docket-nm3 fixed only Close/Quit/Hide/Minimize with an app-wide interceptor.

## Why now
Keys silently stop working on both platforms.

## Touches
Focus handling in the window shell: reclaim focus when the focused handle is no longer painted (FocusHandle::is_rendered).

## Leaves alone
The window shortcut interceptor from docket-nm3; text field editing.

## How to check
Click a project's 'needs you' badge, then press /: search opens. Escape, history keys and Tab work the same way. A window input test covers the badge path.

## Risk or cost
Changes where focus lands after clicks on both platforms.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
