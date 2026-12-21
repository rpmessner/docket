---
id: docket-xg4.13
title: "Small alignment drift: Board header, PR card edges"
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
closed: 2026-12-20
close_reason: "Merged as pull request 450."
stage: "end"
---

## For you
Board "Active epics" sits about 8px right of "All" and "Finished" (capture 02); on PR card #330 the three right-hand controls have staggered right edges (capture 08). Neon critique F22 in notes/2026-12-17-audit-neon-design-critique.md.

## How to check
Board section headers share one left edge; PR card controls share one right edge.

## Visual change
Yes

## Notes
- 2026-12-20 user: Coordinator: #446 (xg4.28) adds its own 8 px Finished-heading padding in board/sections.rs. Whichever of #446 and this ticket's PR merges second must drop that padding so the Finished heading sits on the Board's outer edge like the others.
