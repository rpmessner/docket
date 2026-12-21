---
id: docket-u1l
title: "Answered tab count reads as needing attention"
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
close_reason: "Merged as pull request 330."
---

## For you
The Answered tab is an archive, but its count (109 in the owner capture) uses the same badge as tabs that need the owner (Inbox, Questions, Your steps, Pull requests, Work approvals). It looks like 109 things are waiting. The archive count must not read as attention. The count comes from answered_count() in the tab strip (crates/docket-window/src/view/panes.rs, the "Answered" strip::Item). Mockups before building: for example, no count, or a muted count unlike the attention badge. The owner picks.

## How to check
Open a repo desk that has answered questions: the Answered tab does not show an attention badge, and the other tabs keep theirs.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
