---
id: docket-dnc.37.25
title: "Project picker hides the notification badges: show every project that needs the owner without opening the menu"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "In picker mode every other project with something waiting shows in the top bar with its count, largest first, with a +N more need you overflow that opens the menu with those first; five-project buttons and pins unchanged; rendered tests at 658 and 1198; gate exits 0 merged with 19df481"
---

## Why
Owner, 2026-12-14: "this global dropdown menu hides all the notification bubbles, I hate it". Since the project picker (docket-dnc.37.5) replaced the row of repo buttons, only the selected project and pinned projects show their badges in the top bar; the rest are visible only inside the open menu.

## What to build
With the menu closed, the owner can see which projects have something waiting (questions, Go, pull requests) and how much. Options to weigh with him: bring back a button per project when they fit and fall back to the menu only when they do not; pin every project by default; or show unpinned projects with a badge as buttons automatically.

## Acceptance
- [ ] With six projects at the usual window width, every project with a non-zero badge is visible in the top bar without opening anything
- [ ] One click switches to any of them
- [ ] The picker still scales to twenty projects
