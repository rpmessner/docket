---
id: docket-xg4.12
title: "Ticket reader: empty sections and child status"
type: bug
status: closed
priority: 3
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-18
close_reason: "Merged as pull request 366."
---

## For you
The reader shows "Waiting on: None" and "Unblocks: None" as full sections, pushing Children down (capture 09); child and dependency rows are all link blue, hiding closed / open / in progress; the footer buttons have uneven gaps. Neon critique F21 in notes/2026-12-17-audit-neon-design-critique.md.

## How to check
An epic with no blockers shows Children near the top; child rows show status distinctly from the link.

## Visual change
Yes

## Notes
- 2026-12-18 user: 2026-12-18: restarted on pi anthropic/claude-haiku-5-5 in t2vf (owner switched builds from agy after the quota).
