---
id: docket-dnc.18
title: "Dashboard becomes a board: Blocked, Ready, Building, Done"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.7"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #24: board captured live on the real config and matches the accepted mock-up; Ryan's adjustments follow as new tickets"
---

## What to build
Ryan, 2026-12-13, on first using the Dashboard: "what is this view supposed to be, like a kanban board? maybe we should go in that direction if not". He accepted the mock-up as a starting point ("a good starting point"; he expects to adjust it after using it). Spec decision 22a.

Replace the three-column Dashboard with a board, as in the mock-up at builds/docket-dnc.18/evidence/board-mockup.html (open it in a browser):
- Four columns in flow order: Blocked, Ready, Building, Done, with counts in a sticky header.
- One row per project (epic) with its title, progress bar and "N of M done"; tickets without a parent in a last row, "No project".
- Projects that are entirely done collapse into one line at the bottom.
- Done shows the most recently closed few with "+N more"; other columns page or scroll, never clip.
- Card: title; second line id, then "blocked by <id>" / "blocked by N", "unblocks N", or "closed <date>".
- The bottom bar says Board, not Dashboard. Read-only: no dragging.

The columns and rows come from docket-core (extend the dashboard projection); the window holds no ticket logic.

## Acceptance
- [ ] States and copy: a project with nothing in a column shows a quiet dash, not a sentence per cell; a repo with no open work says so once
- [ ] Narrow window: columns stay equal width and titles truncate; nothing overlaps
- [ ] View-model tests from fixture repos for one project, several projects, parentless tickets and an all-done project
- [ ] The coordinator captures it on the real repos and fixes visible defects before Ryan sees it; then Ryan uses it and says what to change
